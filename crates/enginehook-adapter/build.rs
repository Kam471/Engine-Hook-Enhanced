//! Finds the DirectStorage runtime the tests of the stores load
//! (`enginehook-cache/build_workspace.rs`). Nothing here reaches the product.

#[path = "../enginehook-cache/build_workspace.rs"]
mod workspace;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../enginehook-cache/build_workspace.rs");
    workspace::directstorage();
}
