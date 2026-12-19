---
name: release
description: Cut a stidcart release - version bump PR, v* tag, check the draft, write the release notes as a readable changelog, publish. Use only when the maintainer asks to release, publish or ship a new version; never start one unasked.
---

# Releasing stidcart

`RELEASING.md` is the runbook and the source for every fact here (what the workflow builds, the
tag rules, the tap, signing). Read it first. This skill is the order of work and the two points
where the maintainer decides.

A release goes out only on the maintainer's word. Ask before starting, and ask again before
publishing: a pushed `v*` tag cannot be moved or deleted, and publishing updates the Homebrew tap.

## Steps

1. **Pick the version.** `docs/lcd/ci/release-version.sh` prints the current one. List what has
   merged since the last tag (`git log --oneline <last tag>..origin/main`). A new feature is a
   minor bump, fixes alone a patch. A major bump needs the maintainer's explicit yes.
2. **Bump in a PR.** Set the version in `Cargo.toml` (`[workspace.package]`) and
   `gui/src-tauri/Cargo.toml`, let both lockfiles follow (`cargo update --workspace --offline`
   in each workspace), run the gate, commit as `chore: bump version to X.Y.Z`. The branch must
   be up to date with `main` before it can merge.
3. **Tag the merge commit.** On an up-to-date `main`, check `release-version.sh` prints the new
   version, then `git tag -m "vX.Y.Z" vX.Y.Z` (the message is needed where tags are signed) and
   `git push origin vX.Y.Z`.
4. **Wait for the `Release` run** and read its result. Every job green, and the draft holds the
   files `RELEASING.md` lists plus `SHA256SUMS`.
5. **Try a download from the draft.** At least the command for this machine: verify it against
   `SHA256SUMS`, run `--version`, and exercise what the release adds.
6. **Write the release notes** into the draft (below), with
   `gh release edit vX.Y.Z --notes-file <file>`. The draft starts with GitHub's generated list
   of pull requests; that list is not the notes.
7. **Show the maintainer the notes and what was checked, and ask to publish.** On a yes:
   `gh release edit vX.Y.Z --draft=false`.
8. **Follow the tap.** The `Tap` run here and the `Tests` run in `stid/homebrew-tap` both end
   green. `brew upgrade` is the maintainer's to run.

Say what was not tried (the other platforms' packages, usually) when reporting.

## The release notes

Written for someone who uses stidcart and wants to know what they get, not for someone reading
the commit log.

- **Lead with what is new**, one `##` section per feature, titled by what the user can now do
  ("Take entries back out of a cart"), not by the PR title.
- Open the section with a sentence or two on what was missing and what the release adds.
- Show it: a short `bash` block for a command, the menu path for the app. Say how it behaves in
  the cases a user will meet (defaults, what happens to the cart, what is left out).
- Split by surface when both have it: "On the command line", "In the app".
- **Fixes** get their own `##` section, each as what was wrong and what happens now.
- **"Also in this release"** closes the list: dependency, toolchain and framework updates in a
  line or two, and doc changes worth knowing.
- Leave out housekeeping: version bumps, work-item archiving, CI-only changes.
- Link the guide pages at the tag (`/blob/vX.Y.Z/docs/guide/...`), then end with
  `**Full changelog**: https://github.com/stid/stidcart/compare/<previous tag>...vX.Y.Z`.
- Plain words. No sales adjectives, no emoji, sentence-case headings. Nothing the release does
  not do.

The notes of [v0.33.0](https://github.com/stid/stidcart/releases/tag/v0.33.0) are the model.

A release with no user-facing change (dependencies only) still gets a sentence saying so above
the changelog link.

The notes of a published release can still be edited with `gh release edit`; only its files and
its tag are locked.
