use std::process::Command;
use std::thread;
use std::time::Duration;

#[cfg(target_os = "linux")]
use std::ffi::CString;
#[cfg(target_os = "linux")]
use std::os::unix::fs::FileTypeExt;

#[cfg(target_os = "linux")]
fn mount_fs(source: &str, target: &str, filesystem: &str) -> bool {
    let source = CString::new(source).expect("mount source contains a NUL byte");
    let target = CString::new(target).expect("mount target contains a NUL byte");
    let filesystem = CString::new(filesystem).expect("filesystem name contains a NUL byte");

    let result = unsafe {
        libc::mount(
            source.as_ptr(),
            target.as_ptr(),
            filesystem.as_ptr(),
            0,
            std::ptr::null(),
        )
    };

    if result != 0 {
        eprintln!(
            "init: could not mount {} on {}: {}",
            filesystem.to_string_lossy(),
            target.to_string_lossy(),
            std::io::Error::last_os_error()
        );
        false
    } else {
        true
    }
}

#[cfg(target_os = "linux")]
fn prepare_tmpfs_mount(target: &str) {
    if let Err(error) = std::fs::create_dir_all(target) {
        eprintln!("init: could not create {}: {}", target, error);
    } else if !mount_fs("tmpfs", target, "tmpfs") {
        if let Err(error) = std::fs::create_dir_all(target) {
            eprintln!("init: could not prepare fallback directory {}: {}", target, error);
        }
    }

    set_mode(target, 0o1777);
}

#[cfg(target_os = "linux")]
fn set_mode(path: &str, mode: libc::mode_t) {
    let path_c = CString::new(path).expect("path contains a NUL byte");
    if unsafe { libc::chmod(path_c.as_ptr(), mode) } != 0 {
        eprintln!(
            "init: could not set permissions on {}: {}",
            path,
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(target_os = "linux")]
fn set_system_hostname() {
    let hostname = match std::fs::read_to_string("/etc/hostname") {
        Ok(hostname) => hostname,
        Err(error) => {
            eprintln!("init: could not read /etc/hostname: {}", error);
            return;
        }
    };
    let hostname = hostname.trim();
    if hostname.is_empty() {
        eprintln!("init: /etc/hostname is empty");
        return;
    }

    let hostname = match CString::new(hostname) {
        Ok(hostname) => hostname,
        Err(error) => {
            eprintln!("init: invalid hostname in /etc/hostname: {}", error);
            return;
        }
    };
    if unsafe { libc::sethostname(hostname.as_ptr(), hostname.as_bytes().len()) } != 0 {
        eprintln!(
            "init: could not set system hostname: {}",
            std::io::Error::last_os_error()
        );
    }
}

#[cfg(not(target_os = "linux"))]
fn set_system_hostname() {}

#[cfg(target_os = "linux")]
fn set_device_modes(directory: &str, prefix: &str, mode: libc::mode_t) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("init: could not read {}: {}", directory, error);
            return;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) if entry.file_name().to_string_lossy().starts_with(prefix) => {
                match entry.file_type() {
                    Ok(file_type) if file_type.is_char_device() => {
                        if let Some(path) = entry.path().to_str() {
                            set_mode(path, mode);
                        }
                    }
                    Ok(_) => {}
                    Err(error) => eprintln!(
                        "init: could not inspect {}: {}",
                        entry.path().display(),
                        error
                    ),
                }
            }
            Ok(_) => {}
            Err(error) => eprintln!("init: could not read entry in {}: {}", directory, error),
        }
    }
}

#[cfg(target_os = "linux")]
fn prepare_graphics_runtime() {
    if let Err(error) = std::fs::create_dir_all("/dev/pts") {
        eprintln!("init: could not create /dev/pts: {error}");
    } else {
        mount_fs("devpts", "/dev/pts", "devpts");
    }

    for directory in ["/tmp/.X11-unix", "/run/user/0"] {
        if let Err(error) = std::fs::create_dir_all(directory) {
            eprintln!("init: could not create {}: {}", directory, error);
        }
    }

    prepare_tmpfs_mount("/dev/shm");
    set_mode("/tmp", 0o1777);
    set_mode("/tmp/.X11-unix", 0o1777);
    set_mode("/run/user/0", 0o700);
    set_device_modes("/dev/input", "event", 0o666);
    set_device_modes("/dev", "tty", 0o666);
}

#[cfg(not(target_os = "linux"))]
fn prepare_graphics_runtime() {}

#[cfg(not(target_os = "linux"))]
fn mount_fs(_source: &str, target: &str, filesystem: &str) -> bool {
    eprintln!(
        "init: mounting {} on {} is only supported on Linux",
        filesystem, target
    );
    false
}

#[cfg(not(target_os = "linux"))]
fn prepare_tmpfs_mount(target: &str) {
    eprintln!(
        "init: preparing {} without tmpfs is only supported on Linux",
        target
    );
}

fn gui_autostart_enabled() -> bool {
    match std::fs::read_to_string("/proc/cmdline") {
        Ok(command_line) => !command_line
            .split_whitespace()
            .any(|argument| argument == "droothe.gui=0"),
        Err(error) => {
            eprintln!("init: could not read /proc/cmdline: {}", error);
            true
        }
    }
}

fn main() {
    mount_fs("proc", "/proc", "proc");
    mount_fs("sysfs", "/sys", "sysfs");
    mount_fs("devtmpfs", "/dev", "devtmpfs");
    prepare_tmpfs_mount("/tmp");
    set_system_hostname();
    prepare_graphics_runtime();

    std::env::set_var(
        "PATH",
        "/usr/local/sbin:/usr/local/bin:/bin:/sbin:/usr/bin:/usr/sbin",
    );
    std::env::set_var("HOME", "/root");
    std::env::set_var("TERM", "linux");
    let gui_autostart = gui_autostart_enabled();

    loop {
        let mut shell = Command::new("/bin/sh");
        if gui_autostart {
            shell.arg("-l");
        }

        match shell.spawn() {
            Ok(mut shell) => {
                if let Err(error) = shell.wait() {
                    eprintln!("init: failed waiting for /bin/sh: {error}");
                    thread::sleep(Duration::from_secs(2));
                }
            }
            Err(error) => {
                eprintln!("init: could not start /bin/sh: {error}");
                thread::sleep(Duration::from_secs(2));
            }
        }
    }
}
