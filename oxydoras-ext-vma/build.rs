//! Compile VMA avec le compilateur C++ de la machine : Visual Studio sous Windows, g++ ou clang ailleurs.

fn main() {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .include("vendor/vma")
        .include("vendor/vulkan-headers")
        .file("cpp/vma.cpp")
        .file("cpp/disposition.cpp")
        // Les avertissements de VMA ne nous concernent pas : on ne modifie pas son code.
        .warnings(false)
        // Visual Studio : nos fichiers sont en UTF-8.
        .flag_if_supported("/utf-8")
        .flag_if_supported("-Wno-nullability-completeness");

    // Les `assert` de VMA arrêtent le programme sur une mauvaise utilisation. Comme ceux de Rust, ils restent en debug seulement.
    if std::env::var("PROFILE").is_ok_and(|profile| profile == "release") {
        build.define("NDEBUG", None);
    }

    build.compile("oxydoras_vma");

    println!("cargo::rerun-if-changed=cpp");
    println!("cargo::rerun-if-changed=vendor");
}
