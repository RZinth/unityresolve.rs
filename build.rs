use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=UnityResolve.hpp/UnityResolve.hpp");
    println!("cargo:rerun-if-changed=wrapper.hpp");
    println!("cargo:rerun-if-changed=wrapper.cpp");

    // Set LIBCLANG_PATH if not already set
    setup_libclang_path();

    // Compile the C++ wrapper
    compile_cpp_wrapper();

    // Platform-specific linking
    setup_platform_linking();

    // Generate bindings
    generate_bindings();
}

fn setup_libclang_path() {
    if env::var("LIBCLANG_PATH").is_err() {
        if cfg!(target_os = "windows") {
            let possible_paths = [
                "C:\\Program Files\\LLVM\\bin",
                "C:\\Program Files (x86)\\LLVM\\bin",
                "C:\\LLVM\\bin",
                "C:\\Program Files\\Microsoft Visual Studio\\2022\\Community\\VC\\Tools\\Llvm\\x64\\bin",
                "C:\\Program Files\\Microsoft Visual Studio\\2022\\Professional\\VC\\Tools\\Llvm\\x64\\bin",
                "C:\\Program Files\\Microsoft Visual Studio\\2022\\Enterprise\\VC\\Tools\\Llvm\\x64\\bin",
                "C:\\Program Files (x86)\\Microsoft Visual Studio\\2019\\Community\\VC\\Tools\\Llvm\\x64\\bin",
                "C:\\Program Files (x86)\\Microsoft Visual Studio\\2019\\Professional\\VC\\Tools\\Llvm\\x64\\bin",
                "C:\\Program Files (x86)\\Microsoft Visual Studio\\2019\\Enterprise\\VC\\Tools\\Llvm\\x64\\bin",
            ];
            
            for path in &possible_paths {
                if std::path::Path::new(&format!("{}\\libclang.dll", path)).exists() {
                    env::set_var("LIBCLANG_PATH", path);
                    println!("cargo:warning=Found libclang at: {}", path);
                    break;
                }
            }
        } else if cfg!(target_os = "macos") {
            let possible_paths = [
                "/usr/local/opt/llvm/lib",
                "/opt/homebrew/opt/llvm/lib",
                "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/lib",
            ];
            
            for path in &possible_paths {
                if std::path::Path::new(&format!("{}/libclang.dylib", path)).exists() {
                    env::set_var("LIBCLANG_PATH", path);
                    println!("cargo:warning=Found libclang at: {}", path);
                    break;
                }
            }
        }
    }
}

fn compile_cpp_wrapper() {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .file("wrapper.cpp")
        .include("UnityResolve.hpp")
        .include(".");

    if cfg!(target_os = "windows") {
        build.flag("/std:c++20");
        build.flag("/EHsc");
        build.flag("/permissive-");
        build.flag("/Zc:__cplusplus");
        
        build.define("_SILENCE_CXX17_CODECVT_HEADER_DEPRECATION_WARNING", None);
        build.define("_SILENCE_ALL_CXX17_DEPRECATION_WARNINGS", None);
        
        build.define("WIN32_LEAN_AND_MEAN", None);
        build.define("NOMINMAX", None);
        
        if env::var("CXX").unwrap_or_default().contains("clang") {
            build.flag("-Wno-deprecated-declarations");
        }
    } else {
        build.flag("-std=c++20");
        build.flag("-Wall");
        build.flag("-Wextra");
        build.flag("-Wno-deprecated-declarations");
        build.flag("-fPIC");
        
        if !cfg!(debug_assertions) {
            build.flag("-O2");
            build.flag("-DNDEBUG");
        } else {
            build.flag("-g");
            build.flag("-O0");
        }
        
        if cfg!(target_os = "linux") {
            build.flag("-pthread");
        } else if cfg!(target_os = "macos") {
            build.flag("-mmacosx-version-min=10.15");
        } else if cfg!(target_os = "android") {
            build.flag("-fno-exceptions");
        }
    }

    if cfg!(target_os = "windows") {
        build.define("WINDOWS_MODE", "1");
    } else {
        build.define("WINDOWS_MODE", "0");
    }
    
    if cfg!(target_os = "android") {
        build.define("ANDROID_MODE", "1");
    } else {
        build.define("ANDROID_MODE", "0");
    }
    
    if cfg!(target_os = "linux") && !cfg!(target_os = "android") {
        build.define("LINUX_MODE", "1");
    } else {
        build.define("LINUX_MODE", "0");
    }
    
    if cfg!(target_os = "ios") {
        build.define("IOS_MODE", "1");
    } else {
        build.define("IOS_MODE", "0");
    }
    
    build.define("HARMONYOS_MODE", "0");

    build.compile("unity_resolve_wrapper");
    
    println!("cargo:warning=Successfully compiled C++ wrapper with C++20 support");
}

fn setup_platform_linking() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-lib=kernel32");
        println!("cargo:rustc-link-lib=user32");
        println!("cargo:rustc-link-lib=advapi32");
    }

    #[cfg(target_os = "linux")]
    {
        println!("cargo:rustc-link-lib=dl");
        println!("cargo:rustc-link-lib=pthread");
    }

    #[cfg(target_os = "android")]
    {
        println!("cargo:rustc-link-lib=dl");
        println!("cargo:rustc-link-lib=log");
        println!("cargo:rustc-link-lib=android");
    }

    #[cfg(target_os = "macos")]
    {
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
    }

    #[cfg(target_os = "ios")]
    {
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=UIKit");
    }
}

fn generate_bindings() {
    let mut clang_args = vec![
        "-std=c++20".to_string(),
        "-IUnityResolve.hpp".to_string(),
        "-I.".to_string(),
    ];

    clang_args.push(if cfg!(target_os = "windows") { "-DWINDOWS_MODE=1".to_string() } else { "-DWINDOWS_MODE=0".to_string() });
    clang_args.push(if cfg!(target_os = "android") { "-DANDROID_MODE=1".to_string() } else { "-DANDROID_MODE=0".to_string() });
    clang_args.push(if cfg!(target_os = "linux") && !cfg!(target_os = "android") { "-DLINUX_MODE=1".to_string() } else { "-DLINUX_MODE=0".to_string() });
    clang_args.push(if cfg!(target_os = "ios") { "-DIOS_MODE=1".to_string() } else { "-DIOS_MODE=0".to_string() });
    clang_args.push("-DHARMONYOS_MODE=0".to_string());

    if cfg!(target_os = "windows") {
        clang_args.push("-fms-compatibility".to_string());
        clang_args.push("-fms-extensions".to_string());
        clang_args.push("-DWIN32_LEAN_AND_MEAN".to_string());
        clang_args.push("-DNOMINMAX".to_string());
    } else if cfg!(target_os = "macos") {
        clang_args.push("-mmacosx-version-min=10.15".to_string());
    }

    clang_args.push("-Wno-deprecated-declarations".to_string());
    clang_args.push("-Wno-unused-parameter".to_string());

    let bindings = bindgen::Builder::default()
        .header("wrapper.hpp")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("unity_resolve_.*")
        .enable_cxx_namespaces()
        .derive_default(true)
        .derive_debug(true)
        .derive_copy(true)
        .derive_eq(true)
        .derive_partialeq(true)
        .derive_hash(true)
        .layout_tests(false)
        .generate_comments(false)
        .blocklist_type("std::.*")
        .blocklist_type("UnityResolve.*")
        .blocklist_type("_.*")
        .opaque_type("std::.*")
        .opaque_type("UnityResolve.*")
        .use_core()
        .ctypes_prefix("::core::ffi")
        .clang_args(&clang_args.iter().map(|s| s.as_str()).collect::<Vec<_>>())
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
        
    println!("cargo:warning=Successfully generated Rust bindings");
}