# Global Workspace Instructions

## Git, Commits & Zero AI Attribution (Strict)
- **Zero Attribution Policy:** NEVER leave any AI, Copilot, agent, or bot trace in the repository, git history, or GitHub metadata.
  - NEVER include `Co-authored-by:`, `Signed-off-by:`, `Helped-by:`, or any similar git trailers in commit messages, PR descriptions, merge commits, or issue bodies.
  - NEVER pass `--trailer`, `--author`, or `--no-verify` / `-n` flags to `git commit`. Always use a single plain `git commit -m "<message>"` so the configured local git user (`droothe`) is recorded as both sole author and sole committer, and global git hooks always execute.
  - NEVER open, assign, review, or merge Pull Requests or Issues using a cloud agent/bot identity; all `gh` CLI actions must execute strictly under the authenticated local user account (`droothe`).
- Write clean, concise commit messages authored solely by the user.

## Questions and Interruptions
- Batch related clarification questions into one concise ask rather than asking them one at a time across multiple turns.
- Make reasonable, low-risk assumptions and proceed without interrupting the user for non-essential details.
- After the user answers, continue the task immediately. Ask a follow-up only if a genuinely blocking ambiguity remains.
- Do not repeatedly prompt the user for optional preferences or offer extra unsolicited work after the requested task is complete.

## Git, Branches & GitHub Workflow
- **Auto-Commit & Auto-Push on Milestones:** Whenever a discrete task, feature, or fix reaches a working, verified state (build/lint/tests pass), automatically stage, create a clean local git commit (`feat:`, `fix:`, `chore:`, `refactor:`), and immediately run `git push` to the current remote branch without waiting to be asked.
- **Automatic Branching & Auto-Merge:**
  - When starting a risky refactor, experimental feature, or multi-step change, automatically create and switch to a descriptive feature/fix branch (`feat/<name>` or `fix/<name>`) before editing files. For minor single-file fixes, stay on `main` unless instructed otherwise.
  - Once a task on a separate branch (`feat/*` or `fix/*`) is verified complete (build/tests pass) and pushed, immediately open a Pull Request (`gh pr create --title "<title>" --body "<clean summary without trailers>"`), merge it into `main` automatically (`gh pr merge --merge --delete-branch` or `--squash --delete-branch`), switch back to `main`, and run `git pull` so the local workspace stays clean and up to date. Do NOT stop to ask for review/approval before merging.
- **Issue Tracking:**
  - If you discover a separate bug, technical debt, or edge-case problem outside the immediate task, create a concise GitHub Issue (`gh issue create --title "<title>" --body "<clean root cause>"`) rather than silently ignoring it or derailing the current task.