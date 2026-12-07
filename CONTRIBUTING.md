# Contributing to ACVC

[Português](CONTRIBUTING.pt-BR.md)

**Júlio Fábio Chagas ([`samuraisatoshi`](https://github.com/samuraisatoshi))** maintains ACVC.
Changes travel through a release train inspired by Linux kernel development: `feat/*` and `fix/*` -> `next` -> `rc/vX.Y.Z` -> `main`.
A small change does not make a release. Releases are planned and promoted once.

## 1. Branch topology

| Tier | Branch | Role | Accepted pull requests |
| :--- | :--- | :--- | :--- |
| **Topic** | `feat/<area>-<topic>`, `fix/<area>-<defect>` | Short-lived work branch for one card or one defect. | Targets `next`, or `rc/vX.Y.Z` during a freeze. |
| **Integration** | `next` | Continuous merge window, like linux-next. | Validated features, refactors, tests and tooling. |
| **Release candidate** | `rc/vX.Y.Z` | Stabilization freeze. | Regression fixes with `Fixes: <sha>`, security fixes and documentation. |
| **Mainline** | `main` | Released code only. | One release promotion pull request (`rc/vX.Y.Z -> main`). |

The area is the crate (`domain`, `store`, `app`, `cli`, `tui`, `text`) or `ci`, `docs`, `specs`, `release`.

Rules:

1. Rulesets block direct pushes, force-pushes and deletions on `main`, `next` and `rc/*`.
2. Do not open routine pull requests against `main`.
3. Every pull request needs approval from the code owner (`.github/CODEOWNERS`) and a green `clippy + test` check.
4. Pull requests merge by squash only. The topic branch is deleted after the merge.
5. Tags `vX.Y.Z` exist only on `main`, and only when the maintainer names the version. The release workflow refuses a tag whose commit is not on `main`.
6. Release candidates are branches, not releases. They publish nothing.

## 2. Release train

1. **Merge window.** Topics land on `next` when their card meets its acceptance criteria.
2. **Freeze.** When the planned cards of a release are on `next`, set the package version to `X.Y.Z` on `next` and push `next` to `rc/vX.Y.Z`.
3. **Stabilization.** Only fixes land on `rc/vX.Y.Z`: regressions (`Fixes: <sha>`), security issues and documentation. No new features. Each fix also goes to `next`.
4. **Promotion.** When the checklist in section 5 passes, open one pull request from `rc/vX.Y.Z` into `main` and merge it after the maintainer approves.
5. **Release.** The maintainer tags `vX.Y.Z` on `main`. The release workflow builds and publishes the binaries.

## 3. Engineering rules

1. Hexagonal architecture: the domain crate has no dependency on adapters; repository interfaces live in the domain; the composition root is the CLI.
2. No Rust source file exceeds 540 lines.
3. Comments have at most two lines. Longer rationale lives in a document the comment references.
4. JSON status values stay `on_frontier`, `superseded`, `rejected` and `unmeasured`.
5. No regressions: the documented-session test (`crates/cli/tests/golden_session.rs`) replays the session from the docs against the 0.1.2 transcript. Error bodies may only gain fields. An intended change of behaviour regenerates the transcript in the same pull request and explains why.

## 4. Contribution procedure

1. Create `feat/<area>-<topic>` or `fix/<area>-<defect>` from `next` (from `rc/vX.Y.Z` for a freeze fix).
2. Run the local gates:

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

3. Run Snyk on the changed files. Fix every high or critical issue.
4. Open the pull request against `next` (or `rc/vX.Y.Z` with a `Fixes: <sha>` trailer) and complete `.github/PULL_REQUEST_TEMPLATE.md`.

## 5. Release promotion checklist

- Every card planned for the release is done.
- CI is green on `rc/vX.Y.Z`.
- The documented session runs on the Linux and macOS binaries built from the candidate.
- Snyk is clean on the whole diff since the previous release.
- The release notes in `.github/workflows/release.yml` describe the release.
- The package version equals the tag.

## 6. Repository rulesets

Apply or update the rulesets when the branch governance changes:

```sh
./.github/scripts/enable-branch-protection.sh
```

The script sets squash-only merges, enables private vulnerability reporting, and enforces pull request, CI and code owner rules on `main`, `next` and `rc/*`.
