use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;

fn usage(command: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("usage: {command} [arguments]"),
    )
}

fn run(command: &str, args: &[String]) -> io::Result<()> {
    match command {
        "echo" => {
            println!("{}", args.join(" "));
        }
        "pwd" => println!("{}", env::current_dir()?.display()),
        "ls" => {
            let paths = if args.is_empty() {
                vec![".".to_string()]
            } else {
                args.to_vec()
            };
            for path in paths {
                let path = Path::new(&path);
                if path.is_dir() {
                    for entry in fs::read_dir(path)? {
                        println!("{}", entry?.file_name().to_string_lossy());
                    }
                } else {
                    println!("{}", path.display());
                }
            }
        }
        "cat" => {
            if args.is_empty() {
                return Err(usage("cat"));
            }
            let mut stdout = io::stdout().lock();
            for path in args {
                let contents = fs::read(path)?;
                stdout.write_all(&contents)?;
            }
        }
        "mkdir" => {
            if args.is_empty() {
                return Err(usage("mkdir"));
            }
            for path in args {
                fs::create_dir(path)?;
            }
        }
        "rm" => {
            if args.is_empty() {
                return Err(usage("rm"));
            }
            for path in args {
                let path = Path::new(path);
                if path.is_dir() {
                    fs::remove_dir(path)?;
                } else {
                    fs::remove_file(path)?;
                }
            }
        }
        "cp" => {
            if args.len() != 2 {
                return Err(usage("cp"));
            }
            fs::copy(&args[0], &args[1])?;
        }
        "uname" => println!("drootheOS (Ranix kernel) x86_64"),
        "clear" => print!("\x1b[2J\x1b[H"),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("droothe-utils: unsupported command: {command}"),
            ));
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let invoked_as = Path::new(args.first().map_or("droothe-utils", String::as_str))
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("droothe-utils");
    let invoked_as = invoked_as.strip_suffix(".exe").unwrap_or(invoked_as);
    let (command, command_args) = if invoked_as == "droothe-utils" {
        match args.get(1) {
            Some(command) => (command.as_str(), &args[2..]),
            None => {
                eprintln!("usage: droothe-utils <command> [arguments]");
                process::exit(2);
            }
        }
    } else {
        (invoked_as, &args[1..])
    };

    if let Err(error) = run(command, command_args) {
        eprintln!("{command}: {error}");
        process::exit(1);
    }
}
