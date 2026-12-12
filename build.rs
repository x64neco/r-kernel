fn main() {
    println!("cargo:rustc-link-arg-bin=Agnus=--script=src/link.ld");
    //println!("cargo")
    //agnus

    cc::Build::new() .compiler("clang")
        .file("asm/loop.S")             
        .flag("--target=riscv64-unknown-elf")
        .flag("-march=rv64gc")
        .flag("-mabi=lp64d")
        .compile("loopasm");
}