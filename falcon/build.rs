fn main() {
    println!("cargo:rerun-if-env-changed=FALCON_REPO");
    println!("cargo:rerun-if-env-changed=FALCON_BUILD");
    slint_build::compile("ui/app.slint").unwrap();
}
