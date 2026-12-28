# Release Workflow

This file is the canonical release runbook. The `verify-publish-ready` skill embeds the first-time public launch and recurring release criteria used for automated audits. `.agents/docs/TODO.md` may track derived work, but it is not authoritative for release criteria.

## Prerequisites

- Authenticated with crates.io: `cargo login`.
- All intended changes committed. `cargo-release` rejects dirty trees.
- On the `main` branch.
- CI passing.
- `cargo-release` installed: `cargo install cargo-release`.
- Agents must invoke Cargo through `./.agents/bin/cargo.sh` except when deliberately troubleshooting the wrapper with an explicit `CARGO_TARGET_DIR` under `.agents-workspace/tmp/`. Humans can use their normal Cargo environment.

## Crate Release

The workspace uses [cargo-release](https://github.com/crate-ci/cargo-release) to handle the full release lifecycle: version bump, crates.io publish, git tag, and push. Each crate is versioned independently.

A real release does not drive cargo-release directly, though: the version bump goes through a **release PR**, and the release harness drives cargo-release one step at a time either side of it — see [Release Harness](#release-harness-toolsrelease-harness) below. The invocations here are the single-crate escape hatch and the mental model for what the harness is orchestrating.

```sh
# Release a single crate (dry run)
cargo release patch -p winterbaume-s3

# Actually perform the release
cargo release patch -p winterbaume-s3 --execute

# Release multiple crates at once
cargo release patch -p winterbaume-s3 -p winterbaume-sqs --execute
```

Agents should run the same subcommands through the wrapper:

```sh
./.agents/bin/cargo.sh release patch -p winterbaume-s3
```

Replace `patch` with `minor` or `major` as appropriate.

### What cargo-release Does

1. Bumps the version in the target crate's `Cargo.toml`.
2. Commits the version bump: `chore: release winterbaume-s3 v0.1.1`.
3. Publishes the crate to crates.io, skipping `publish = false` crates.
4. Tags the commit: `winterbaume-s3-v0.1.1`.
5. Pushes the commit and tag to `origin`.

The pushed `winterbaume-server-vX.Y.Z` tag triggers the binary release workflow.

### Configuration

Configured in `[workspace.metadata.release]` in the root `Cargo.toml`:

| Setting | Value | Purpose |
|---------|-------|---------|
| `shared-version` | `false` | Each crate is versioned independently |
| `allow-branch` | `["main"]` | Only release from `main` |
| `tag-name` | `{{crate_name}}-v{{version}}` | Per-crate tags compatible with cargo-dist |
| `verify` | `false` | Skip build verification during publish because cross-crate dependencies may not be on crates.io yet |

### Excluded From Publishing

- `winterbaume-e2e-tests`: `publish = false`
- `smithy-codegen`: `publish = false`
- `sccache-wrapper`: `publish = false`
- `release-harness`: `publish = false`

### Release Harness (`tools/release-harness/`)

A single Rust binary owns the release lifecycle: it both classifies per-crate semver bumps from `git diff` since each crate's last `<crate>-v<ver>` tag and drives the chunked `cargo release` invocations that respect the crates.io `publish_new` rate limit (default: 5 new crates per 10 minutes, which would otherwise reject a workspace-wide release upfront).

Six subcommands. The version bump reaches `main` through a **release PR**, so the steady-state flow interleaves harness steps with review:

| # | Step | Command |
|---|------|---------|
| 1 | Classify the bumps | `plan` |
| 2 | Draft the changelogs and apply the versions | `changelog`, `version-bump --execute` |
| 3 | Open the release PR | ( git / `gh`; not the harness ) |
| 4 | Review and merge into `main` | ( GitHub ) |
| 5 | Publish the crates | `publish --execute` |
| 6 | Tag the merge commit, signed | `tag --execute` |
| 7 | Push the tags | ( same `tag --execute` run, unless `--no-push` ) |

`batch` is the bypass mode for first launch or targeted retries, where there is no release PR to go through.

```sh
# Steps 1-2: classify, draft the changelogs, apply the versions to the manifests
./.agents/bin/cargo.sh run -p release-harness -- plan
./.agents/bin/cargo.sh run -p release-harness -- changelog
./.agents/bin/cargo.sh run -p release-harness -- version-bump                         # dry-run
./.agents/bin/cargo.sh run -p release-harness -- version-bump --execute

# Steps 3-4: commit the bump + changelogs on a branch, open the PR, merge it.

# Step 5, from the merge commit on main: publish only — no bump, no commit, no tag
./.agents/bin/cargo.sh run -p release-harness -- publish                              # dry-run
./.agents/bin/cargo.sh run -p release-harness -- publish --execute --no-confirm

# Steps 6-7: signed tags on the merge commit, pushed
./.agents/bin/cargo.sh run -p release-harness -- tag                                  # dry-run
./.agents/bin/cargo.sh run -p release-harness -- tag --execute

# Bypass mode: chunked publish at one version across every (or a listed) crate
./.agents/bin/cargo.sh run -p release-harness -- batch --version 0.1.0                # dry-run
./.agents/bin/cargo.sh run -p release-harness -- batch --version 0.1.0 --execute --sign --no-confirm
./.agents/bin/cargo.sh run -p release-harness -- batch --version 0.1.0 --crates winterbaume-s3 winterbaume-sqs --execute
```

#### `plan` — discovery + per-crate semver classification

For each publishable crate, resolve the latest `<crate>-v<X.Y.Z>` tag, `git diff` since, classify:

| Outcome | Trigger |
|---------|---------|
| `unchanged` | No files changed since the tag. |
| `skip` | Only cosmetic files changed: `README.md`, `CHANGELOG.md`, `NOTICE`, `LICENSE`, images, or anything under a `docs/` subdirectory. Not published. |
| `patch` | At least one substantive file changed (`src/**`, `tests/**`, `Cargo.toml`, ...) and no new public symbols added. |
| `minor` | A new `pub fn` / `pub struct` / `pub enum` / `pub trait` / `pub mod` / `pub const` / `pub static` / `pub type` / `pub use` line was added under `src/**` since the last tag. |
| `major` | `cargo-semver-checks check-release` reports at least one breaking lint at the candidate level. Under 0.y.z this resolves to `0.y → 0.(y+1)`. |
| `pinned` | Operator forced a literal version in `release-plan-overrides.toml`. |
| `initial` | No prior `<crate>-v<ver>` tag — publish at the current `Cargo.toml` version with no bump. |

For the `major` escalation to fire, install the tool: `cargo install cargo-semver-checks`. Without it, the harness falls back to the heuristic alone and warns. It never silently downgrades.

Per-crate overrides go in `release-plan-overrides.toml` at the repo root (checked in when used). Override entries always win over the heuristic + semver-checks classification:

```toml
[bumps]
winterbaume-ec2 = "minor"     # force a level
winterbaume-foo = "skip"      # exclude
winterbaume-bar = "0.3.1"     # pin a literal version
```

Output: `release-plan.toml` at the repo root (gitignored) plus a stdout summary grouped by bump level.

#### `changelog` — per-crate CHANGELOG drafts

Reads `release-plan.toml`. For each non-skip crate, runs `git log <last-tag>..HEAD -- <crate-dir>/`, buckets commits by conventional-commit-style prefix (`feat:` → Added, `fix:` → Fixed, etc.), and prepends a fresh `## v<next> - <date>` section to that crate's `CHANGELOG.md`. The root umbrella `CHANGELOG.md` gets a matching dated rollup. Drafts are mechanical — polish the wording (or invoke the `generate-changelog` skill) before committing.

#### `version-bump` — apply the planned versions to the manifests

A thin driver over `cargo release version`. It reads `release-plan.toml`, groups the entries by their literal `next` version, and runs one `cargo release version <next> -p <crates>... --allow-branch '*' --execute` per group. cargo-release does the actual editing: it rewrites the crate's `[package] version`, follows the workspace-inheritance chain into the root `[workspace.dependencies].<crate>.version`, preserves comments and inline-table spacing, leaves a path-only dep entry alone, and refreshes `Cargo.lock`.

```
$ release-harness version-bump
wb-a         0.2.0 -> 0.2.1  (patch)
wb-b         0.3.0 -> 0.8.0  (pinned)
wb-umbrella  0.7.0 -> 0.8.0  (pinned)

3 crate(s) across 2 target version(s)

$ cargo release version 0.2.1 -p wb-a --allow-branch '*' --execute
$ cargo release version 0.8.0 -p wb-b -p wb-umbrella --allow-branch '*' --execute

(dry run — re-run with --execute to write)
```

What the plan buys over calling cargo-release by hand:

| Behaviour | Detail |
|-----------|--------|
| Dry run by default | Prints the per-crate `current -> next` table and the invocations it would run. `--execute` runs them. |
| Idempotent | Each crate is dispatched at its literal `next`, never a level — `cargo release version patch` re-run bumps a second time, the same literal re-run is a no-op. Crates already at `next` are dropped from the dispatch entirely, so a partially-applied run is safe to repeat. `initial` entries ( `next` == `current` ) are always no-ops. |
| Pre-flight drift check | A manifest matching neither `current` nor `next` means the plan no longer describes this tree: every such crate is reported and nothing is invoked. cargo-release catches only the downgrade direction, and only after it has already written the earlier groups. |
| One invocation per target version | `cargo release version` applies one version to every package it is given, so crates sharing a `next` ride along together. Each invocation re-reads workspace metadata — budget roughly a minute per group on this workspace. |
| Aborts on failure | A failing group stops the run with cargo-release's exit status; later groups are not invoked. |

`--allow-branch '*'` is passed because cargo-release otherwise refuses to run outside the configured release branch, and bumping on a topic branch for review is the whole point of this subcommand. Nothing is published here. `--no-confirm` is passed too — the table above is the preview. The harness makes no git commit; review the diff and commit it yourself.

This step is **required** in the PR-based flow: it produces the diff the release PR carries. `publish` refuses to bump manifests itself ( see below ), so a tree that has not been through `version-bump` and the PR merge cannot be published.

Commit the result together with the `changelog` output, open the PR, and merge it into `main`. Keep `release-plan.toml` for the remaining steps — `publish` and `tag` both read it, and both would have to be re-derived by a fresh `plan` otherwise.

#### `publish` — one chunked publish in dependency order

Takes every crate the plan dispatches, each with its concrete `next` version, sorts them into one workspace-topological order ( dependencies first ), and runs a single chunked `cargo release` over that order, in-process. A chunk may hold crates bound for different versions. Without `--execute`, prints the version groups and the publish order chunk by chunk and exits. With `--execute`, drives the actual publish.

The order is across versions, not within each version: a crate's target version says nothing about where it sits in the dependency graph. Driving the version groups one after another, as earlier versions of the harness did, ran them in key order, so the `0.2.1` group that depends on `winterbaume-core` `0.3.0` would have been published before the `0.3.0` group that holds core.

**It publishes and nothing else.** The bump is already committed on `main` ( that is what the release PR was for ) and the tags belong on the merge commit after crates.io has accepted every crate, so this stage owns neither the version step, nor the release commit, nor the tags, nor the push:

| Guard | Behaviour |
|-------|-----------|
| Manifest pre-flight | Every crate the plan dispatches must already sit at its `next` version. Checked across *all* crates before the first one is published, so a stale tree is a clean refusal rather than a half-published release. |
| Dirty tree | Refused. There is no release commit to fold the changes into, and `cargo publish` would either reject the tree or ship uncommitted work. |
| Branch check | HEAD not contained in `origin/main` prints a warning ( the remote-tracking ref may simply be stale — `git fetch origin` ). Not fatal: a rerun after a partial publish is a legitimate reason to be elsewhere. |
| Tags | Not created. The run ends by printing the `tag` invocation to follow it with. |

`--all-in-one` restores the pre-PR behaviour ( bump + commit + publish + tag + push in one command ) for the rare case that warrants it; `--tag` runs the `tag` stage at HEAD immediately after a successful publish, with the same checks it applies on its own.

Each crate is dispatched at its version, not at its bump level, because a level keyword is the wrong dispatch currency in two ways:

- **The version step is not idempotent under a level.** `cargo release version patch` re-run bumps a *second* time. A chunk that was partially bumped before a failure — a crash or Ctrl+C midway through the step — would have its already-bumped crates moved again on resume, silently skipping a version number.
- **A level disables the resumability prune.** `batch` can only drop crates whose target is already on crates.io when it knows the concrete target; given a level it prints `skipping pre-flight crates.io resumability check` and prunes nothing.

The plan already computes `next` for every bumping crate, so `publish` dispatches that. Because one run carries every version, the number of distinct versions does not add partial chunks; in `--all-in-one` mode a chunk runs one `cargo release version` per target version it contains.

Within `batch`, the version step is additionally computed per crate rather than per chunk: only the crates not yet at their target are handed to `cargo release version`. Under a level dispatch ( reachable through `batch --version patch`, the bypass mode ) a crate whose current version is *not* on crates.io is treated as already bumped and left alone. When the crates.io lookup itself fails, that check reports "not published" and the crate is skipped — the safe direction, since a skipped bump surfaces as a failed or pruned publish, whereas a spurious bump burns a version number that cannot be unpublished.

#### `tag` — sign the merge commit's per-crate tags and push them

Creates one annotated `<crate>-v<version>` tag per published crate at the commit the release landed on, then pushes them. Signed by default ( `--no-sign` opts out ). Dry run by default; `--execute` writes.

```
$ release-harness tag
workspace root: /home/moriyoshi/src/winterbaume
plan:           /home/moriyoshi/src/winterbaume/release-plan.toml
tagging commit: bf5ae40199d8c354818b4db55b78119d02a299d0 (HEAD)

manifests at bf5ae401…: all 12 at their planned version.
containment: bf5ae401… is contained in origin/main.
crates.io: all 12 crate(s) published.
winterbaume-dynamodb-v0.3.0  create
…
```

Four checks run before anything is created, because a wrong tag is far more expensive than a refused run — the next `plan` diffs each crate against its latest tag, so a tag on the wrong commit ( or on a version nobody can download ) makes real changes disappear from the following release:

| Check | Why | Override |
|-------|-----|----------|
| Manifest versions at the tagged commit | Catches "the release PR has not merged yet" and "you are tagging `main` from before the merge". A crate that inherits its version from the workspace is reported as unverifiable rather than failing. | `--at <rev>` to tag a different commit |
| Containment in `origin/main` | Tagging a commit the remote has never seen would push work that never went through the PR. Skipped with a note when the remote-tracking ref is absent. | `--allow-unmerged`, `--remote`, `--branch` |
| Published on crates.io | Tags follow the publish, never precede it. | `--allow-unpublished` |
| Existing tags | A tag already at the requested commit is left alone ( locally ) or not re-pushed ( on `origin` ). A tag pointing anywhere else aborts the run — published tags are never moved silently. | delete the tag deliberately |

When any tag is still to be created, a fifth check makes sure git can create it. It checks for a committer identity ( `git var GIT_COMMITTER_IDENT`, the same strict lookup `git tag` uses ). For signed tags with `gpg.format = ssh`, it also checks for a `user.signingkey` or `gpg.ssh.defaultKeyCommand`, and that a path-valued key exists. The check writes nothing, so the dry run fails exactly as `--execute` would. It matters most in a fresh clone: a clone does not inherit the original checkout's local `git config`, which is how the 2026-11-27 tag run failed at its first `git tag -s`. Copy `user.name`, `user.email`, `gpg.format` and `user.signingkey` into the clone, or pass `--no-sign` for unsigned tags. `publish --tag`, `publish --all-in-one` and `batch` run the same check before their first upload, because they commit or tag only after crates.io has accepted the crates.

Everything is a state probe first and an action second, so a re-run after a partial failure creates only what is missing. `--no-push` stops after creating the tags locally; otherwise every tag missing on the remote is pushed, which is what triggers the cargo-dist binary release for `winterbaume-server-vX.Y.Z`.

**Tags go up one `git push` at a time, and must stay that way.** GitHub Actions discards push events entirely when a single push carries more than three tags — not merely the tags past the third, all of them — so a bulk push lands every ref on the remote and triggers nothing. That is how `winterbaume-server-v0.2.6` reached `origin` on 2026-08-18 without starting the binary release: twelve tags, one push, zero workflow runs. The harness now pushes one ref per invocation ( `batch::push_batches` ), which is also what `batch` does for its chunk tags. Consolidating them back into one push is a silent release failure, not a tidy-up.

#### `batch` — direct chunked publish, no plan file

The bypass mode. Takes `--version <level-or-semver>` and an optional `--crates <names>...` / `--crates-file <path>` subset, runs the same chunked-publish logic without going through a plan. Used for:

- **First launch.** No prior tags exist, every crate ships at the same fresh version. Drive the entire workspace in one `batch` run.
- **Targeted retries.** A specific crate fails mid-cycle; re-run just that one without re-classifying the whole workspace. This works on the merge commit of a release PR too: when the crates are already at their versions and the tree is clean, `batch` has nothing to commit and publishes ( and tags ) the tree as committed.

Chunked-publish behaviour (shared by `publish` and `batch`):

- Reads workspace members via `cargo metadata`, drops `publish = false` crates, topologically sorts the in-scope subset so dependencies publish before dependants. The order follows the *declared* normal and build dependencies, optional ones included, because crates.io requires every one of them to exist. `cargo metadata`'s resolved graph leaves out optional dependencies whose features are off; sorting by it once put the umbrella crate, which declares every service crate as optional, first ( 2026-12-01 ). Dev-dependencies do not order anything.
- Skips crates that are already at the target version on crates.io, making mid-launch retries idempotent. Pass `--skip-version-check` to opt out. The check asks the sparse index ( `index.crates.io`, a CDN ) first, and the crates.io API only for a version the index does not list yet; both retry rate limits and broken connections. Calling the API once per crate got `429` for most of a 239-crate release, which `publish` took for "not published" and `tag` refused to tag.
- Per chunk, runs `cargo release <version> -p crate1 -p crate2 ...` with optional `--sign`, `--no-confirm`. Sleeps `--sleep` seconds between chunks (default: 660 = 600s rate window + 60s buffer).
- A chunk that fails with crates.io HTTP 429 ("publish_new" rate limit) is retried automatically: tees cargo's output, parses the embedded `Please try again after <date> GMT` deadline, sleeps until then plus `--retry-buffer` seconds (default: 30), and re-runs the same chunk. Up to `--max-retries` retries per chunk (default: 3); other failure modes still abort immediately.
- A failing chunk that is not a recoverable rate-limit hit aborts with a non-zero exit code. Re-running resumes from the first crate not yet at the target version on crates.io.
- The cargo executable is configurable via `--cargo <path>` or the `WB_CARGO` environment variable, so the harness can be pointed at the project's wrapper script.

Operational notes:

- **First-launch wall time.** 240 new crates ÷ 5 per chunk × 660 s/chunk ≈ 8.5 hours unattended. Plan accordingly, or request a higher `publish_new` rate from crates.io support before launch and raise `--chunk-size` to match.
- **Subsequent releases.** After the first launch every crate already exists on crates.io, so the much higher `publish_existing` rate applies and `publish` (or a `batch --chunk-size <large>`) finishes in minutes.

`release-plan.toml` is gitignored, but `publish` and `tag` both read it after the release PR has merged — keep the file from the `plan` run that produced the PR rather than regenerating it, since a fresh `plan` taken after the bump landed would classify the crates against a different baseline. `release-plan-overrides.toml` is not gitignored — when overrides are used, they should be visible in the same PR that lands the changelog draft.

## Binary Release

Binary releases are managed by [cargo-dist](https://github.com/axodotdev/cargo-dist) and automated via GitHub Actions.

### Trigger

The `winterbaume-server-vX.Y.Z` tag — pushed by `release-harness tag`, or by `cargo release` in the bypass flow — automatically triggers the release workflow. You can also push a tag manually:

```sh
git tag winterbaume-server-v0.1.1
git push origin winterbaume-server-v0.1.1
```

Push it **on its own**. A push carrying more than three tags delivers no push event at all, so the tag arrives on the remote and nothing runs — see the `tag` subcommand above.

If a tag is already on the remote from such a push, re-pushing it is a no-op, and it cannot be deleted and re-created either: the "Versioned tags" repository ruleset forbids deleting, moving or force-updating `*-v*` tags. Release it with a manual run instead.

### Releasing an existing tag by hand

The release workflow also has a `workflow_dispatch` trigger that takes an existing tag:

```sh
gh workflow run release.yml --ref main -f tag=winterbaume-server-v0.2.9
```

Use it when a tag never triggered a run, or when its run failed for a reason that is fixed on `main` but not in the tagged commit. A tag-triggered run, including a re-run of one, uses the workflow and `dist-workspace.toml` of the tagged commit, so it repeats the failure. A manual run:

- runs the workflow from the branch it is started on ( `--ref main` );
- checks out, tests and builds the tagged commit: CI receives the tag as its `ref` input, and every release job checks the tag out;
- replaces nothing in the tagged source except `[dist.github-custom-runners]`, which it copies from the workflow's revision of `dist-workspace.toml` into the tagged one before `dist` plans the build ( `.github/scripts/apply-dist-runner-overrides.py` ). If the tagged file already has a different table, the run fails rather than merge the two;
- creates the GitHub Release on the tagged commit.

The crates are already on crates.io at that point ( `release-harness publish` runs before `tag` ), so a manual run only produces the binaries and the GitHub Release. It fails if a release for the tag already exists.

### What Happens

1. The CI workflow runs first: fmt, clippy, test, examples, and E2E.
2. If CI passes, cargo-dist builds `winterbaume-server` for all target platforms.
3. A GitHub Release is created on the tagged commit. GitHub refuses the workflow token ( HTTP 403 `Resource not accessible by integration` ) when that commit is not the tip of any branch, as happens once another PR has merged into `main`, so the step first creates a branch `release/<tag>` at the commit if no branch points there, and deletes it once the release exists. If a run dies before deleting it, delete the branch by hand. The release holds:
   - Platform archives (`.tar.xz` for Unix, `.zip` for Windows)
   - SHA-256 checksums, per asset and as a combined `sha256.sum`
   - `LICENSE`, `README.md`, and `CHANGELOG.md` bundled in each archive

### Target Platforms

The list `dist-workspace.toml` actually builds. Five archives per release:

| Target | OS |
|--------|----|
| `aarch64-apple-darwin` | macOS (Apple Silicon) |
| `x86_64-apple-darwin` | macOS (Intel) |
| `aarch64-unknown-linux-gnu` | Linux (ARM64) |
| `x86_64-unknown-linux-gnu` | Linux (x86_64, glibc) |
| `x86_64-pc-windows-msvc` | Windows (x86_64) |

Two further targets were configured at first launch and dropped in commit `6b26b75` ( 2026-05-11 ) because neither could be built from GitHub runners:

| Target | OS | Why it was dropped |
|--------|----|--------------------|
| `x86_64-unknown-linux-musl` | Linux (x86_64, musl/static) | musl.cc times out from GitHub runners ( curl exit 28 ) |
| `aarch64-pc-windows-msvc` | Windows (ARM64) | a rustup-stable bump inside cargo-xwin surfaced a ring/clang `/imsvc` flag mismatch |

Both need upstream movement before they can come back. Until then, a release carrying archives for them would be a surprise, not a regression — check `dist-workspace.toml` rather than this table if the two ever disagree.

### Configuration Files

- `dist-workspace.toml`: cargo-dist workspace configuration. `[dist.github-custom-runners]` pins `aarch64-apple-darwin` to `macos-15`: dist 0.31.0 defaults it to `macos-14`, which GitHub Actions rejects ( "The configuration 'macos-14-arm64-us-default' is not supported", 2026-11-25 ).
- `.github/workflows/release.yml`: generated by `cargo dist generate --mode=ci` and then edited by hand ( the CI gate, the pinned dist installer, the `workflow_dispatch` path ). Every `dist` call passes `--allow-dirty` for that reason; do not regenerate it without carrying the edits over.
- `Cargo.toml` `[profile.dist]`: release profile with `lto = "thin"`

## Release Execution Checklist

- [ ] Start from a clean worktree on `main`.
- [ ] Confirm the `verify-publish-ready` skill reports no first-time launch blockers if this is the first public release.
- [ ] Run local verification or confirm the same checks pass in CI: fmt, clippy, workspace tests, examples, Terraform E2E, docs build, and cargo-dist release plan.
- [ ] Regenerate API coverage and README if any service, Terraform converter, or generated service page changed before release.
- [ ] Generate or refresh `CHANGELOG.md` with the `generate-changelog` skill, including relevant per-crate changelogs for the release set.
- [ ] For steady-state releases, run the release harness: `./.agents/bin/cargo.sh run -p release-harness -- plan`, inspect `release-plan.toml`, then `./.agents/bin/cargo.sh run -p release-harness -- changelog` and review the per-crate CHANGELOG diffs.
- [ ] Apply the versions: `./.agents/bin/cargo.sh run -p release-harness -- version-bump` to preview, then `--execute`. Keep `release-plan.toml` — `publish` and `tag` both read it later.
- [ ] Open the release PR with the bump, the per-crate changelogs, and the umbrella rollup. Commits must be signed. Merge it into `main` once CI is green.
- [ ] From the merge commit on `main` ( `git fetch origin && git switch main && git pull --ff-only` ), dry-run the publish: `./.agents/bin/cargo.sh run -p release-harness -- publish` for the plan-driven case, or `./.agents/bin/cargo.sh run -p release-harness -- batch --version <ver>` for first-launch / single-version mode. Budget the wall time accordingly for first launch (~8.5 hours for 240 new crates at the default rate, less if a higher rate is granted).
- [ ] Publish: re-run the same harness command with `--execute --no-confirm` ( add `--sign` for the `batch` path, which creates commits and tags of its own ).
- [ ] Tag the merge commit and push the tags: `./.agents/bin/cargo.sh run -p release-harness -- tag` to preview, then `--execute`. Tags are signed by default; the `winterbaume-server-vX.Y.Z` tag in that push triggers the binary release.
- [ ] Verify GitHub Release artefacts, checksums, bundled `LICENSE`, bundled `README.md`, and platform archive contents.
- [ ] Verify docs deploy after release: look for text new in this release on `https://winterbau.me/`. A successful `Deploy Docs` run alone does not show that the live site changed.
- [ ] Publish the public announcement with exact version, supported surfaces, known limitations, contribution policy, and security contact.
