//! # UnityResolve Rust Bindings
//! 
//! This crate provides Rust bindings for the UnityResolve.hpp library,
//! enabling runtime introspection and manipulation of Unity game assemblies.
//! 
//! ## Features
//! 
//! - Cross-platform support (Windows, Linux, Android, iOS)
//! - Support for both Il2Cpp and Mono Unity backends
//! - Safe Rust API with comprehensive error handling
//! - Assembly, class, field, and method enumeration
//! - Unity object manipulation (GameObjects, Transforms, etc.)
//! - Dump functionality for reverse engineering
//! - Boxing utilities for method invocation
//! 
//! ## Quick Start
//! 
//! ```rust,no_run
//! use baex::*;
//! use std::ptr;
//! 
//! // Initialize with Unity module handle (get this from your DLL injection)
//! let unity_handle = ptr::null_mut(); // Replace with actual Unity module handle
//! let unity_resolve = UnityResolve::new(unity_handle, Mode::Il2Cpp);
//! unity_resolve.thread_attach();
//! 
//! // Get an assembly and explore its contents
//! if let Ok(assembly) = unity_resolve.get_assembly("UnityEngine.CoreModule.dll") {
//!     println!("Assembly: {}", assembly.name().unwrap_or_default());
//!     
//!     for class in assembly.get_classes() {
//!         if let Some(class_name) = class.name() {
//!             println!("Class: {}", class_name);
//!             
//!             // Explore fields
//!             for field in class.get_fields() {
//!                 if let Some(field_name) = field.name() {
//!                     println!("  Field: {} (offset: {})", field_name, field.offset());
//!                 }
//!             }
//!             
//!             // Explore methods
//!             for method in class.get_methods() {
//!                 if let Some(method_name) = method.name() {
//!                     println!("  Method: {} (static: {})", method_name, method.is_static());
//!                 }
//!             }
//!         }
//!     }
//! }
//! 
//! // Find and manipulate GameObjects
//! if let Some(player) = GameObject::find("Player") {
//!     if let Some(transform) = player.get_transform() {
//!         let position = transform.get_position();
//!         println!("Player position: ({}, {}, {})", position.x, position.y, position.z);
//!         
//!         // Move player
//!         transform.set_position(Vector3::new(10.0, 0.0, 5.0));
//!     }
//! }
//! 
//! // Dump all assemblies to file for analysis
//! let _ = unity_resolve.dump_to_file("./unity_dump_");
//! ```
//! 
//! ## Error Handling
//! 
//! Most operations return `Result<T, UnityResolveError>` for proper error handling:
//! 
//! ```rust,no_run
//! use baex::*;
//! 
//! # let unity_resolve = UnityResolve::new(std::ptr::null_mut(), Mode::Il2Cpp);
//! match unity_resolve.get_assembly("NonExistent.dll") {
//!     Ok(assembly) => println!("Found assembly: {}", assembly.name().unwrap_or_default()),
//!     Err(UnityResolveError::AssemblyNotFound(name)) => println!("Assembly {} not found", name),
//!     Err(e) => println!("Error: {}", e),
//! }
//! ```
//! 
//! ## Safety
//! 
//! This library provides safe Rust wrappers around unsafe C++ code. However:
//! 
//! - Always ensure the Unity module is properly loaded before initialization
//! - Call `thread_attach()` before using Unity APIs from new threads
//! - Call `thread_detach()` when done (automatically handled by Drop)
//! - Raw pointers returned by some functions are managed by Unity's GC
//! 
//! ## Platform Support
//! 
//! - **Windows**: Full support with MSVC and Clang
//! - **Linux**: Full support with GCC/Clang
//! - **Android**: Full support with NDK
//! - **iOS**: Full support with Xcode
//! - **macOS**: Full support with Xcode/Homebrew LLVM

pub mod unity_resolve;

// Re-export main types for convenience
pub use unity_resolve::{
    // Error handling
    UnityResolveError, Result,
    
    // Core types
    UnityResolve, UnityResolveGlobal, Assembly, Class, Field, Method, MethodArg,
    UnityString, Mode, AssemblyLoad,
    
    // Math types
    Vector2, Vector3, Vector4, Quaternion, Matrix4x4, Bounds, Plane, Ray, Rect, Color,
    
    // Unity object types
    GameObject, Camera, Transform, Component, UnityObject, Behaviour, MonoBehaviour,
    Rigidbody, Collider, CapsuleCollider, BoxCollider, Animator, Mesh, Renderer,
    
    // Utility types
    Time, Screen, Physics, LayerMask,
    
    // C# system types
    CsType, FieldInfo, UnityArray, List, Dictionary,
    
    // Helper modules
    boxing
};