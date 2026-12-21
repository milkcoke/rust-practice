

# Project Structure

## Syntax
Rust uses 4 spaces instead of tab

## Macro 
Function and macro 
```rust
fn main() {
    println!("Hello, World!");
}
```
Macro consists of `!` , it's different to the function

## Build
Cargo is a package manager \
This is already installed if you used rustup for rustc installation.

```bash
$ cargo build # build only
$ cargo run # build and run
$ cargo check # only compile
$ cargo update # Update the dependencies
$ cargo docs --open # Open the local repository documentation
```

## Dependencies
`Cargo.toml`  follows semantic versioning

```toml
[package]
name = "guessing_game"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.10.5"
```

When external dependencies included, Cargo pull registry from [Creates.io](https://crates.io/) which is the open source registry over rust users.

