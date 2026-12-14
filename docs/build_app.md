# Build app for release

## Dependencies

### Debian-based

* `musl-tools`

### Arch

* `musl`

### Rust

```sh
rustup target add x86_64-unknown-linux-musl
```


## Build commands

### Linux

```sh
cargo build --release --target=x86_64-unknown-linux-musl
```


## Release

1. Run the tests (`cargo test`, including the end-to-end tests in `tests/`) and `cargo clippy --all-targets`.
2. Set the version in `Cargo.toml` and commit it (`Release X.Y.Z`).
3. Build the static binary (see above) and check `cz --version`.
4. Tag and publish, with release notes (new, changed, how to update):

```sh
git tag X.Y.Z && git push origin main X.Y.Z
gh release create X.Y.Z target/x86_64-unknown-linux-musl/release/cz --title X.Y.Z --notes-file notes.md
```
