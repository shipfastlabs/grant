fn main() {
    println!("cargo::rerun-if-changed=database/migrations/rust");
    println!("cargo::rerun-if-changed=src/rust/tests/database/migrations");
}
