fn main() {
    println!("cargo:rerun-if-changed=assets/rustshot.rc");
    println!("cargo:rerun-if-changed=assets/rustshot.ico");
    embed_resource::compile("assets/rustshot.rc", embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed the RustShot icon");
}
