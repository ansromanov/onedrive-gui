# AGENTS.md — onedrive-gui

> Canonical instructions for this repository, read by Claude Code, Codex and other
> agents. Keep it short: no file tree and no symbol index, they rot. Use `ls`, `grep`
> and the module docs instead.

onedrive-gui is a Windows-style tray app, settings and Dolphin sync marks for abraunegg/onedrive. Licence: MIT OR Apache-2.0. This repository is public: nothing private
(credentials, host names, internal paths, other people's licensed material) goes in.

## Layout

- `daemon/` (Rust) — runs one `onedrive --monitor --confdir <account>` per account, parses its output, serves status on D-Bus (`org.onedrivegui.Daemon`).
- `app/` (C++/Qt6/QML) — tray icon, flyout, settings, notifications; talks only to the daemon.
- `dolphin/` — optional KDE plugin with sync marks. `packaging/arch/` — the pacman package.

## Rules worth knowing

- The GUI never touches synced files or the onedrive database.
- The daemon runs onedrive only as `--monitor --confdir`, `--confdir --display-quota`, `--resync --resync-auth` after a settings change, and `--reauth --auth-files`. It stops onedrive with SIGTERM only, never SIGKILL.
- The unit conflicts with `onedrive.service` so two instances never sync one account.

## Gate

Run this before opening a pull request. CI runs the same checks.

```sh
just check   # rustfmt, clippy -D warnings, shellcheck, the file-size gate, then tests/run.sh
```

## Testing

Every feature and fix starts with a failing test: write the test, run it and see it fail, then change the
code until it passes. CI (`scripts/require-tests.py`) fails a pull request that changes production code
without changing a test; for a change that cannot have one (a pure move, a comment), write
`[skip-tests: <reason>]` in the pull request description.

`tests/run.sh` runs the daemon's unit tests, a smoke test on a private D-Bus with a fake onedrive, and the Dolphin plugin check. No real account is ever involved. Add or update tests with every behaviour change; say in the pull request why
something cannot be tested.

## Workflow

- Work in a git worktree on a branch, never on `main`. Fetch and base the branch on the latest `origin/main`.
- `main` is protected: every change is a pull request with green CI. Never push to `main`.
- A large pull request (more than 200 changed lines without lockfiles, or more than 10 files) links an issue:
  `Closes #N`. Open the issue yourself when there is none, and also for a problem you find during other
  work or a request made in chat. CI checks it (`scripts/require-issue.py`); Dependabot is exempt.
- Open the pull request first, without auto-merge: `gh pr create --title "fix: what changed" --body-file body.md`.
  Run `/code-review` on it and fix the confirmed findings and push. Then mark the review done with a
  comment that names the current head:
  `gh pr comment <url> --body "<!-- code-review: done --> head $(git rev-parse HEAD): findings fixed"` (run from the branch's checkout, after the push).
  Only then turn auto-merge on: `gh pr merge --auto --squash`. If a session ends before that, the scheduled
  `dependabot` job (`dependabot-automerge.yml`, from `ansromanov/ci-workflows`) arms a pull request whose owner's marker
  names its current head, or merges it at once when it is already mergeable; a new commit voids the marker.
  To hold a marked pull request, convert it to a draft (turning auto-merge off is not enough). Then handle the review-bot threads (`gh-pr-threads wait|list|resolve`) and follow
  `gh pr checks --watch`. Never merge by hand or with `--admin`. Small tasks of one subsystem go into one pull
  request (`Closes #A`, `Closes #B`). Dependabot's pull requests get auto-merge from
  `dependabot-automerge.yml`; the same workflow arms a marked pull request as the owner (`RELEASE_TOKEN`).
- The review is the author's own `/code-review` and the marker comment above; the required check `code-review`
  (`.github/workflows/code-review.yml`, from `ansromanov/ci-workflows`) is green only when the marker names the head.
  No review bot gates merges.
- Commit messages and pull request titles are [Conventional Commits](https://www.conventionalcommits.org)
  (`feat:`, `fix:`, `docs:`, `refactor:`, `ci:`, `chore:`); the changelog and versions come from them.
- Files stay at or below 800 production lines (`scripts/check-file-size.py`). Split the module; never raise
  the limit or add to `scripts/file-size-baseline.txt` (it can only shrink).
- Update the documentation in the same pull request as the behaviour: README.md.
- Releases are automatic except the decision to publish: `release-pr.yml` keeps the pull
  request `chore(release): vX.Y.Z` up to date once a day (03:00 UTC) and on demand (`gh workflow run
  release-pr.yml`), never on every merge (the version and the notes come from the Conventional Commits).
  Dispatch it only when a release is due (a security fix, a broken released version, a fix someone is
  waiting for, a deployment that needs the version) and say why in the run's summary or a comment.
  Only the owner merges it to publish. Never bump the version or write release notes by hand.
- Never commit secrets. CI scans for them; a finding is a blocker, not noise.
