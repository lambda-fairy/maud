# Release process

Replace `X.Y.Z` below with the release version.

1. Update the [changelog](CHANGELOG.md): leave an empty `Unreleased` section,
   add a dated `X.Y.Z` section with the changes since the previous release, and
   update the comparison links at the bottom of the file.
2. Update the versions in [`maud`](maud/Cargo.toml) and
   [`maud_macros`](maud_macros/Cargo.toml). Also update `maud`'s
   `maud_macros` dependency version.
3. Update the `#![doc(html_root_url = "...")]` attributes in
   [`maud`](maud/src/lib.rs) and [`maud_macros`](maud_macros/src/lib.rs) to
   point to the new docs.rs versions.
4. Update the docs lockfile so it records the new local crate versions:
   `cd docs && cargo update`.
5. Run `cargo test --workspace` and `cd docs && cargo check`. Create a release
   branch from the latest `main` (for example,
   `git switch -c release-X.Y.Z origin/main`), commit and push the changes,
   then open a PR. Address any failures and merge after the PR checks pass.
6. Create an annotated tag on the merged release commit and push that tag:
   `git tag -a vX.Y.Z <merge-commit> -m "<quote>"` and
   `git push origin vX.Y.Z`. Use a [My Little Pony quote](https://mlp.fandom.com/wiki/Maud_Pie#Quotes)
   for the annotation.
7. [Create a GitHub release](https://github.com/lambda-fairy/maud/releases/new)
   against `vX.Y.Z`.
8. Verify the release-triggered [Publish docs workflow](https://github.com/lambda-fairy/maud/actions?query=workflow%3A%22Publish+docs%22)
   completes successfully.
9. Publish the crates from the workspace root, in dependency order:
   `cargo publish -p maud_macros`, then `cargo publish -p maud`. Confirm both
   `X.Y.Z` versions are available on crates.io. Make sure crates.io publishing
   credentials are configured; never commit credentials to the repository.
