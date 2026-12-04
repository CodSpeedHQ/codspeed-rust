fn main() {
    println!("cargo:rustc-check-cfg=cfg(codspeed)");
    println!("cargo:rustc-check-cfg=cfg(codspeed_build)");
}
