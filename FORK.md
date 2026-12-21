# Working in this fork

This repository is a personal fork of [anomalyco/hex](https://github.com/anomalyco/hex).
It adds exactly three files that upstream does not have:

- `.github/workflows/fork-windows-x64.yml` — the cheap build: Windows x64
  executables only, no Linux, no ARM64, no installers, no test suite.
- `.github/workflows/fork-windows.yml` — builds and tests Hex on GitHub-hosted runners.
- `FORK.md` — this file.

They exist because the upstream workflows need things only the upstream repository
has: the `blacksmith-*` macOS runners (`compile.yml`, `check-macos.yml`,
`test-builds.yml`, `release.yml`) and the `release` environment with Apple and
Azure signing, AWS OIDC, Cloudflare, the AUR, and Homebrew. Those jobs would sit
in the queue or fail here, so this fork does not use them.

All three live on `dev` and nowhere else. Nothing in this fork is ever sent
upstream: keep them out of any branch that becomes a pull request.

## Remotes

```
origin    https://github.com/ezshua/hex       push here
upstream  https://github.com/anomalyco/hex    fetch only, pushes are disabled
```

`dev` tracks `upstream/dev`, so `git pull` on `dev` brings in upstream's work.
`git push` always goes to `origin` (`remote.pushDefault`), whatever the branch.

## Branch model

- `dev` = `upstream/dev` plus one commit holding the three files above. Never
  commit anything else to it.
- Feature branches start from `upstream/dev`, not from this `dev`, so they carry
  no fork-only files and stay clean for an upstream pull request.
- The fork workflows take the branch to build as an input, so a feature branch
  never needs a workflow file in it.

## Running CI

1. Push the branch to the fork:

   ```powershell
   git push -u origin feat/my-change
   ```

2. On GitHub: **Actions → Fork Windows x64 → Run workflow**, leave the branch
   selector on `dev`, and set **ref** to the branch to build (`feat/my-change`;
   empty builds `dev` itself). One `windows-latest` job compiles the unsigned
   x64 executables and uploads `fork-<sha>-windows-x86_64` (`hex.exe` and
   `hex.com`). No Linux, no ARM64, no installers, no test suite: this is the
   fewest runner minutes for something to run.

3. When you need the full suite or the installers, use **Actions → Fork Windows
   → Run workflow** instead, with the same **ref** and:

   - **check** — the full Windows suite: `cargo fmt --check`,
     `cargo clippy --release --all-targets`, `cargo nextest run --release
     --profile ci` on x64 (Vulkan) and ARM64, plus the executable checks
     (no Visual C++ Redistributable, `vulkan-1.dll` delay-loaded, GUI subsystem).
     Uploads `hex-windows-x86_64` and `hex-windows-aarch64` (`target/release/hex.exe`).
   - **package** — the release-layout builds for all four desktop targets through
     `build-desktop.yml`, then `hex-setup-<version>-windows-<x64|arm64>.exe`
     installers that are installed and uninstalled on native runners. Slower: it
     builds Linux x64 and ARM64 too, because that reusable workflow has no
     platform switch.

The **Downloads** job of `Fork Windows` links every artifact of its run; the
x64 workflow's artifact is on its own run page. Everything is unsigned, so
Windows SmartScreen wants **More info → Run anyway**, and Smart App Control
blocks the unsigned setup engine (the bare `hex.exe` still runs).

Equivalent from a terminal, with the GitHub CLI:

```powershell
gh workflow run fork-windows-x64.yml --ref dev -f ref=feat/my-change
gh workflow run fork-windows.yml --ref dev -f ref=feat/my-change -f check=true -f package=false
gh run watch
```

## Staying current with upstream

```powershell
git fetch upstream
git pull                     # on dev: rebases onto upstream/dev, replaying the one fork commit
git push --force-with-lease  # dev's fork commit is rewritten, so this needs the lease
```

Then move the working branches onto the new base:

```powershell
git rebase upstream/dev feat/my-change
```

The one fork commit only ever adds files, so both rebases are conflict-free
unless upstream starts using the same three paths.

`fork-windows-x64.yml` repeats upstream's Windows x64 build by hand, so it can
rot without a merge conflict. Re-read its header comment after upstream changes
`build-desktop.yml`, `check-windows.yml`, or `scripts/build-windows.sh`.

## Upstream pull requests

A feature branch started from `upstream/dev` is already the right shape. Before
opening the PR, confirm it contains no fork-only file:

```powershell
git log --oneline upstream/dev..feat/my-change
git diff --stat upstream/dev..feat/my-change -- .github FORK.md   # must print nothing
```

`.github/`, `CODEOWNERS`, `src/updater*`, `*.entitlements`, and the release
scripts need the maintainer's approval (see `AGENTS.md`), and upstream's
`hex-agent-policy` check rejects a patch that touches them from the automated
pipeline. Do not send `fork-windows.yml`, `fork-windows-x64.yml`, or `FORK.md`
in a PR.

## One-time GitHub setup for the fork

1. **Enable Actions.** *Settings → Actions → General → Allow all actions and
   reusable workflows*. A fork shows *Workflows aren't being run on this forked
   repository* until you confirm it once.
2. **Keep the fork public.** Standard runners are free and unmetered for public
   repositories, and the ARM runners the workflows use (`ubuntu-24.04-arm`,
   `windows-11-arm`) are public-repository only.
3. **Disable the workflows that cannot work here** — *Actions → the workflow →
   ⋯ → Disable workflow*: `Release`, `Test builds`, `Deploy`, `AUR check`,
   `Release TypeScript`, `Release iOS`. Leaving them on means every push to `dev`
   starts a run that fails on a missing environment or waits forever on a
   `blacksmith-*` runner. `Compile` and `hex-agent-policy` can stay: they run on
   pull requests and pass without secrets.

## Notes

- The first build of a commit is cold. `Swatinem/rust-cache` keeps the cache per
  repository, so a second run of the same branch is much faster. The Windows
  build compiles ggml and the Vulkan backend and can take an hour cold;
  `build-desktop.yml` gives it `timeout-minutes: 120`.
- Artifacts are kept 14 days and require a GitHub login to download.
- Caching: `Swatinem/rust-cache` holds the crate registry and tool binaries;
  a commit-keyed `actions/cache` entry holds `source/target` and restores the
  newest one for the MSVC toolset and `Cargo.lock`, so a rerun of the same
  commit compiles nothing and the next commit only its own delta. Each save is
  about a gigabyte, and old entries fall out of the 10 GB cache quota on their
  own.
- `HEX_TEST_BUILD=1` is compiled in for `package` and for the x64 workflow, so
  these builds never self-update and cannot replace an installed Hex.
- `check` and `package` are independent: `check` alone gives a runnable
  `hex.exe` from the test suite, `package` gives the installer.
- Both fork workflows share one concurrency group, and a fresh dispatch cancels
  the run in flight, so only one build ever holds the cache and the runners.
