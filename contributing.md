# Contributing
We expect every pull request to match a issue, if your work doesnt already match an issue please open one
## First issues
If this is your first contribution you may want to look for issues with the "good first issue" label
## Running the code locally
```bash
git clone https://github.com/B3ella/marmota.git
cd marmota
cargo run
```
## Project Structure
- `src/main.rs` — CLI entry point
- `src/config.rs` — configuration loading and default settings
- `src/daily_note.rs` — controls the flow of application. get latest note, create daily note, read template etc.
- `src/interpreter/mod.rs` — generates a daily note based on a template, last note and date
- `src/interpreter/template.rs` — parses the string template into an array of tokens
- `.github/workflows/ci.yml` — pipeline definition
## Before opening a pull request
Before opening a pull request make sure your code passes
```bash
cargo build --verbose --locked
cargo test --verbose
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo llvm-cov --all-features --workspace --fail-under-lines 95 --locked
```
## Building from source
```bash
git clone https://github.com/B3ella/marmota.git
cd marmota
cargo build --release
```
The built binary will be available at:
```bash
./target/release/marmota
```
## building With Nix
```bash
nix build .#default
```
This builds the `marmota` package using the included flake.
