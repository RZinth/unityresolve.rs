use ::std::ffi::{CStr, CString};
use std::fmt;

// ==================== Error Handling ====================

#[derive(Debug, Clone)]
pub enum UnityResolveError {
    NotInitialized,
    InvalidParameter(String),
    AssemblyNotFound(String),
    ClassNotFound(String),
    FieldNotFound(String),
    MethodNotFound(String),
    InvalidIndex(usize),
    NullPointer,
    StringConversionError,
    UnityApiError(String),
}

impl fmt::Display for UnityResolveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnityResolveError::NotInitialized => write!(f, "UnityResolve not initialized"),
            UnityResolveError::InvalidParameter(msg) => write!(f, "Invalid parameter: {}", msg),
            UnityResolveError::AssemblyNotFound(name) => write!(f, "Assembly not found: {}", name),
            UnityResolveError::ClassNotFound(name) => write!(f, "Class not found: {}", name),
            UnityResolveError::FieldNotFound(name) => write!(f, "Field not found: {}", name),
            UnityResolveError::MethodNotFound(name) => write!(f, "Method not found: {}", name),
            UnityResolveError::InvalidIndex(idx) => write!(f, "Invalid index: {}", idx),
            UnityResolveError::NullPointer => write!(f, "Null pointer encountered"),
            UnityResolveError::StringConversionError => write!(f, "String conversion failed"),
            UnityResolveError::UnityApiError(msg) => write!(f, "Unity API error: {}", msg),
        }
    }
}

impl std::error::Error for UnityResolveError {}

pub type Result<T> = std::result::Result<T, UnityResolveError>;

// Include the generated bindings
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// Import specific functions from the root module to avoid conflicts
use root::{
    // Core initialization and threading
    unity_resolve_init, unity_resolve_thread_attach, unity_resolve_thread_detach,
    
    // Assembly operations
    unity_resolve_get_assembly, unity_resolve_get_assembly_name, unity_resolve_get_assembly_class_count,
    unity_resolve_get_assembly_class,
    
    // Class operations
    unity_resolve_get_class_name, unity_resolve_get_class_namespace, unity_resolve_get_class_parent,
    unity_resolve_get_class_field_count, unity_resolve_get_class_method_count,
    unity_resolve_get_class_field, unity_resolve_get_class_method,
    
    // Field operations
    unity_resolve_get_field_name, unity_resolve_get_field_offset, unity_resolve_is_field_static,
    unity_resolve_field_get_value_int, unity_resolve_field_set_value_int,
    unity_resolve_field_get_value_float, unity_resolve_field_set_value_float,
    unity_resolve_field_get_value_bool, unity_resolve_field_set_value_bool,
    unity_resolve_field_get_value_object, unity_resolve_field_set_value_object,
    
    // Static field operations
    unity_resolve_field_get_static_value_int, unity_resolve_field_set_static_value_int,
    unity_resolve_field_get_static_value_float, unity_resolve_field_set_static_value_float,
    unity_resolve_field_get_static_value_bool, unity_resolve_field_set_static_value_bool,
    unity_resolve_field_get_static_value_object, unity_resolve_field_set_static_value_object,
    
    // Method operations
    unity_resolve_get_method_name, unity_resolve_is_method_static, unity_resolve_get_method_function_ptr,
    unity_resolve_method_invoke_no_args, unity_resolve_method_invoke_one_arg,
    unity_resolve_method_runtime_invoke, unity_resolve_method_compile,
    unity_resolve_method_invoke_with_args,
    
    // Method argument inspection
    unity_resolve_method_get_arg_count, unity_resolve_method_get_arg,
    unity_resolve_method_arg_get_name, unity_resolve_method_arg_get_type_name,
    
    // String operations
    unity_resolve_string_new, unity_resolve_string_to_cstr,
    unity_resolve_string_get_length, unity_resolve_string_clear,
    
    // Object creation and finding
    unity_resolve_class_new_instance, unity_resolve_class_find_objects_by_type,
    unity_resolve_free_object_array,
    
    // GameObject operations
    unity_resolve_gameobject_find, unity_resolve_gameobject_find_with_tag,
    unity_resolve_gameobject_get_transform, unity_resolve_gameobject_get_active,
    unity_resolve_gameobject_set_active,
    
    // Camera operations
    unity_resolve_camera_get_main, unity_resolve_camera_get_current, unity_resolve_camera_get_all_count,
    unity_resolve_camera_world_to_screen_point, unity_resolve_camera_screen_to_world_point,
    unity_resolve_camera_get_fov, unity_resolve_camera_set_fov,
    
    // Transform operations
    unity_resolve_transform_get_position, unity_resolve_transform_set_position,
    unity_resolve_transform_get_rotation, unity_resolve_transform_set_rotation,
    unity_resolve_transform_get_local_scale, unity_resolve_transform_set_local_scale,
    unity_resolve_transform_get_child_count, unity_resolve_transform_get_child,
    unity_resolve_transform_get_parent,
    
    // Time operations
    unity_resolve_time_get_time, unity_resolve_time_get_delta_time,
    unity_resolve_time_get_time_scale, unity_resolve_time_set_time_scale,
    
    // Screen operations
    unity_resolve_screen_get_width, unity_resolve_screen_get_height,
    
    // Physics operations
    unity_resolve_physics_linecast, unity_resolve_physics_raycast,
    unity_resolve_physics_ignore_collision,
    
    // LayerMask operations
    unity_resolve_layermask_name_to_layer, unity_resolve_layermask_layer_to_name,
    
    // Rigidbody operations
    unity_resolve_rigidbody_get_velocity, unity_resolve_rigidbody_set_velocity,
    unity_resolve_rigidbody_get_detect_collisions, unity_resolve_rigidbody_set_detect_collisions,
    
    // Collider operations
    unity_resolve_collider_get_bounds_center, unity_resolve_collider_get_bounds_extents,
    
    // Behaviour operations
    unity_resolve_behaviour_get_enabled, unity_resolve_behaviour_set_enabled,
    
    // Animator operations
    unity_resolve_animator_get_bone_transform,
    
    // Component operations
    unity_resolve_component_get_transform, unity_resolve_component_get_gameobject,
    unity_resolve_component_get_tag,
    
    // Object operations (Unity Object)
    unity_resolve_object_get_name, unity_resolve_object_instantiate, unity_resolve_object_destroy,
    
    // Array operations
    unity_resolve_array_new, unity_resolve_array_get_length,
    unity_resolve_array_get_element, unity_resolve_array_set_element,
    
    // Vector operations
    unity_resolve_vector3_normalize, unity_resolve_vector3_dot, unity_resolve_vector3_distance,
    
    // Quaternion operations
    unity_resolve_quaternion_euler, unity_resolve_quaternion_to_euler,
    unity_resolve_quaternion_look_rotation,
    
    // Mesh operations
    unity_resolve_mesh_get_bounds,
    
    // Renderer operations
    unity_resolve_renderer_get_bounds,
    
    // CapsuleCollider operations
    unity_resolve_capsule_collider_get_center, unity_resolve_capsule_collider_get_direction,
    unity_resolve_capsule_collider_get_height, unity_resolve_capsule_collider_get_radius,
    
    // BoxCollider operations
    unity_resolve_box_collider_get_center, unity_resolve_box_collider_get_size,
    
    // Assembly loading (Mono injection)
    unity_resolve_assembly_load,
    
    // Type operations
    unity_resolve_type_get_name, unity_resolve_type_get_size, unity_resolve_type_get_cs_type,
    
    // Helper functions for argument preparation
    unity_resolve_box_value_int, unity_resolve_box_value_float, unity_resolve_box_value_bool,
    
    // Dump functionality
    unity_resolve_dump_to_file
};

#[derive(Debug, Clone, Copy)]
pub enum Mode {
    Il2Cpp = 0,
    Mono = 1,
}

pub struct UnityResolve {
    initialized: bool,
}

impl UnityResolve {
    pub fn new(hmodule: *mut ::std::ffi::c_void, mode: Mode) -> Self {
        unsafe {
            unity_resolve_init(hmodule, mode as i32);
        }
        Self { initialized: true }
    }

    pub fn thread_attach(&self) {
        if self.initialized {
            unsafe {
                unity_resolve_thread_attach();
            }
        }
    }

    pub fn thread_detach(&self) {
        if self.initialized {
            unsafe {
                unity_resolve_thread_detach();
            }
        }
    }

    pub fn get_assembly(&self, name: &str) -> Result<Assembly> {
        if !self.initialized {
            return Err(UnityResolveError::NotInitialized);
        }

        if name.is_empty() {
            return Err(UnityResolveError::InvalidParameter("Assembly name cannot be empty".to_string()));
        }

        let c_name = CString::new(name)
            .map_err(|_| UnityResolveError::InvalidParameter("Assembly name contains null bytes".to_string()))?;
        
        let assembly_ptr = unsafe { unity_resolve_get_assembly(c_name.as_ptr()) };
        
        if assembly_ptr.is_null() {
            Err(UnityResolveError::AssemblyNotFound(name.to_string()))
        } else {
            Ok(Assembly { ptr: assembly_ptr })
        }
    }

    pub fn dump_to_file(&self, path: &str) -> Result<()> {
        if !self.initialized {
            return Err(UnityResolveError::NotInitialized);
        }

        if path.is_empty() {
            return Err(UnityResolveError::InvalidParameter("Path cannot be empty".to_string()));
        }

        let c_path = CString::new(path)
            .map_err(|_| UnityResolveError::InvalidParameter("Path contains null bytes".to_string()))?;
        
        unsafe {
            unity_resolve_dump_to_file(c_path.as_ptr());
        }
        Ok(())
    }
}

impl Drop for UnityResolve {
    fn drop(&mut self) {
        if self.initialized {
            self.thread_detach();
        }
    }
}

pub struct Assembly {
    ptr: *mut ::std::ffi::c_void,
}

impl Assembly {
    pub fn name(&self) -> Result<String> {
        let name_ptr = unsafe { unity_resolve_get_assembly_name(self.ptr) };
        if name_ptr.is_null() {
            return Err(UnityResolveError::NullPointer);
        }

        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str()
                .map_err(|_| UnityResolveError::StringConversionError)
                .map(|s| s.to_string())
        }
    }

    pub fn class_count(&self) -> usize {
        unsafe { unity_resolve_get_assembly_class_count(self.ptr) as usize }
    }

    pub fn get_class(&self, index: usize) -> Result<Class> {
        let count = self.class_count();
        if index >= count {
            return Err(UnityResolveError::InvalidIndex(index));
        }

        let class_ptr = unsafe { unity_resolve_get_assembly_class(self.ptr, index as i32) };
        if class_ptr.is_null() {
            Err(UnityResolveError::NullPointer)
        } else {
            Ok(Class { ptr: class_ptr })
        }
    }

    pub fn get_classes(&self) -> Vec<Class> {
        let count = self.class_count();
        let mut classes = Vec::with_capacity(count);
        
        for i in 0..count {
            if let Ok(class) = self.get_class(i) {
                classes.push(class);
            }
        }
        
        classes
    }

    pub fn find_class(&self, name: &str) -> Result<Class> {
        for class in self.get_classes() {
            if let Some(class_name) = class.name() {
                if class_name == name {
                    return Ok(class);
                }
            }
        }
        Err(UnityResolveError::ClassNotFound(name.to_string()))
    }
}

pub struct Class {
    ptr: *mut ::std::ffi::c_void,
}

impl Class {
    pub fn name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_get_class_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }

    pub fn namespace(&self) -> Option<String> {
        let namespace_ptr = unsafe { unity_resolve_get_class_namespace(self.ptr) };
        if namespace_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(namespace_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }

    pub fn parent(&self) -> Option<String> {
        let parent_ptr = unsafe { unity_resolve_get_class_parent(self.ptr) };
        if parent_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(parent_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }

    pub fn field_count(&self) -> usize {
        unsafe { unity_resolve_get_class_field_count(self.ptr) as usize }
    }

    pub fn method_count(&self) -> usize {
        unsafe { unity_resolve_get_class_method_count(self.ptr) as usize }
    }

    pub fn get_field(&self, index: usize) -> Option<Field> {
        let field_ptr = unsafe { unity_resolve_get_class_field(self.ptr, index as i32) };
        if field_ptr.is_null() {
            None
        } else {
            Some(Field { ptr: field_ptr })
        }
    }

    pub fn get_method(&self, index: usize) -> Option<Method> {
        let method_ptr = unsafe { unity_resolve_get_class_method(self.ptr, index as i32) };
        if method_ptr.is_null() {
            None
        } else {
            Some(Method { ptr: method_ptr })
        }
    }

    pub fn get_fields(&self) -> Vec<Field> {
        let count = self.field_count();
        let mut fields = Vec::with_capacity(count);
        
        for i in 0..count {
            if let Some(field) = self.get_field(i) {
                fields.push(field);
            }
        }
        
        fields
    }

    pub fn get_methods(&self) -> Vec<Method> {
        let count = self.method_count();
        let mut methods = Vec::with_capacity(count);
        
        for i in 0..count {
            if let Some(method) = self.get_method(i) {
                methods.push(method);
            }
        }
        
        methods
    }
    
    pub fn new_instance(&self) -> Option<*mut ::std::ffi::c_void> {
        let ptr = unsafe { unity_resolve_class_new_instance(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(ptr)
        }
    }
    
    pub fn find_objects_by_type(&self) -> Vec<*mut ::std::ffi::c_void> {
        let mut count = 0;
        let array_ptr = unsafe { unity_resolve_class_find_objects_by_type(self.ptr, &mut count) };
        
        if array_ptr.is_null() || count == 0 {
            return Vec::new();
        }
        
        // Convert the C array to a Rust Vec
        let mut result = Vec::with_capacity(count as usize);
        for i in 0..count {
            unsafe {
                let obj_ptr = *array_ptr.offset(i as isize);
                result.push(obj_ptr);
            }
        }
        
        // Free the allocated C array
        unsafe {
            unity_resolve_free_object_array(array_ptr);
        }
        
        result
    }
}

pub struct Field {
    ptr: *mut ::std::ffi::c_void,
}

impl Field {
    pub fn name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_get_field_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }

    pub fn offset(&self) -> i32 {
        unsafe { unity_resolve_get_field_offset(self.ptr) }
    }

    pub fn is_static(&self) -> bool {
        unsafe { unity_resolve_is_field_static(self.ptr) }
    }
    
    pub fn get_value_int(&self, instance: *mut ::std::ffi::c_void) -> i32 {
        unsafe { unity_resolve_field_get_value_int(self.ptr, instance) }
    }
    
    pub fn set_value_int(&self, instance: *mut ::std::ffi::c_void, value: i32) {
        unsafe { unity_resolve_field_set_value_int(self.ptr, instance, value) }
    }
    
    pub fn get_value_float(&self, instance: *mut ::std::ffi::c_void) -> f32 {
        unsafe { unity_resolve_field_get_value_float(self.ptr, instance) }
    }
    
    pub fn set_value_float(&self, instance: *mut ::std::ffi::c_void, value: f32) {
        unsafe { unity_resolve_field_set_value_float(self.ptr, instance, value) }
    }
    
    pub fn get_value_bool(&self, instance: *mut ::std::ffi::c_void) -> bool {
        unsafe { unity_resolve_field_get_value_bool(self.ptr, instance) }
    }
    
    pub fn set_value_bool(&self, instance: *mut ::std::ffi::c_void, value: bool) {
        unsafe { unity_resolve_field_set_value_bool(self.ptr, instance, value) }
    }
    
    pub fn get_value_object(&self, instance: *mut ::std::ffi::c_void) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_field_get_value_object(self.ptr, instance) }
    }
    
    pub fn set_value_object(&self, instance: *mut ::std::ffi::c_void, value: *mut ::std::ffi::c_void) {
        unsafe { unity_resolve_field_set_value_object(self.ptr, instance, value) }
    }
    
    // Static field operations
    pub fn get_static_value_int(&self) -> i32 {
        let mut value = 0;
        unsafe { unity_resolve_field_get_static_value_int(self.ptr, &mut value) }
        value
    }
    
    pub fn set_static_value_int(&self, value: i32) {
        unsafe { unity_resolve_field_set_static_value_int(self.ptr, value) }
    }
    
    pub fn get_static_value_float(&self) -> f32 {
        let mut value = 0.0;
        unsafe { unity_resolve_field_get_static_value_float(self.ptr, &mut value) }
        value
    }
    
    pub fn set_static_value_float(&self, value: f32) {
        unsafe { unity_resolve_field_set_static_value_float(self.ptr, value) }
    }
    
    pub fn get_static_value_bool(&self) -> bool {
        let mut value = false;
        unsafe { unity_resolve_field_get_static_value_bool(self.ptr, &mut value) }
        value
    }
    
    pub fn set_static_value_bool(&self, value: bool) {
        unsafe { unity_resolve_field_set_static_value_bool(self.ptr, value) }
    }
    
    pub fn get_static_value_object(&self) -> *mut ::std::ffi::c_void {
        let mut value = std::ptr::null_mut();
        unsafe { unity_resolve_field_get_static_value_object(self.ptr, &mut value) }
        value
    }
    
    pub fn set_static_value_object(&self, value: *mut ::std::ffi::c_void) {
        unsafe { unity_resolve_field_set_static_value_object(self.ptr, value) }
    }
}

pub struct Method {
    ptr: *mut ::std::ffi::c_void,
}

impl Method {
    pub fn name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_get_method_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }

    pub fn is_static(&self) -> bool {
        unsafe { unity_resolve_is_method_static(self.ptr) }
    }

    pub fn function_ptr(&self) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_get_method_function_ptr(self.ptr) }
    }
    
    pub fn invoke_no_args(&self, instance: *mut ::std::ffi::c_void) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_method_invoke_no_args(self.ptr, instance) }
    }
    
    pub fn invoke_one_arg(&self, instance: *mut ::std::ffi::c_void, arg1: *mut ::std::ffi::c_void) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_method_invoke_one_arg(self.ptr, instance, arg1) }
    }
    
    // Enhanced method invocation with multiple arguments
    pub fn runtime_invoke(&self, instance: *mut ::std::ffi::c_void, args: &[*mut ::std::ffi::c_void]) -> *mut ::std::ffi::c_void {
        unsafe {
            unity_resolve_method_runtime_invoke(
                self.ptr,
                instance,
                args.as_ptr() as *mut *mut ::std::ffi::c_void,
                args.len() as i32
            )
        }
    }
    
    // Method argument inspection
    pub fn get_arg_count(&self) -> usize {
        unsafe { unity_resolve_method_get_arg_count(self.ptr) as usize }
    }
    
    pub fn get_arg(&self, index: usize) -> Option<MethodArg> {
        let arg_ptr = unsafe { unity_resolve_method_get_arg(self.ptr, index as i32) };
        if arg_ptr.is_null() {
            None
        } else {
            Some(MethodArg { ptr: arg_ptr })
        }
    }
    
    pub fn get_args(&self) -> Vec<MethodArg> {
        let count = self.get_arg_count();
        let mut args = Vec::with_capacity(count);
        
        for i in 0..count {
            if let Some(arg) = self.get_arg(i) {
                args.push(arg);
            }
        }
        
        args
    }
    
    pub fn compile(&self) {
        unsafe { unity_resolve_method_compile(self.ptr) }
    }
    
    pub fn invoke_with_args(&self, instance: *mut ::std::ffi::c_void, args: &[*mut ::std::ffi::c_void]) -> *mut ::std::ffi::c_void {
        unsafe {
            // Convert slice to individual arguments for variadic function
            match args.len() {
                0 => unity_resolve_method_invoke_with_args(self.ptr, instance, 0),
                1 => unity_resolve_method_invoke_with_args(self.ptr, instance, 1, args[0]),
                2 => unity_resolve_method_invoke_with_args(self.ptr, instance, 2, args[0], args[1]),
                3 => unity_resolve_method_invoke_with_args(self.ptr, instance, 3, args[0], args[1], args[2]),
                _ => {
                    // For more than 3 args, fall back to runtime_invoke
                    self.runtime_invoke(instance, args)
                }
            }
        }
    }
}

pub struct MethodArg {
    ptr: *mut ::std::ffi::c_void,
}

impl MethodArg {
    pub fn name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_method_arg_get_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
    
    pub fn type_name(&self) -> Option<String> {
        let type_ptr = unsafe { unity_resolve_method_arg_get_type_name(self.ptr) };
        if type_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(type_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
}

pub struct UnityString {
    ptr: *mut ::std::ffi::c_void,
}

impl UnityString {
    pub fn new(s: &str) -> Option<Self> {
        let c_str = CString::new(s).ok()?;
        let ptr = unsafe { unity_resolve_string_new(c_str.as_ptr()) };
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }

    pub fn to_string(&self) -> Option<String> {
        let c_str_ptr = unsafe { unity_resolve_string_to_cstr(self.ptr) };
        if c_str_ptr.is_null() {
            return None;
        }

        unsafe {
            let c_str = CStr::from_ptr(c_str_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
    
    pub fn get_length(&self) -> i32 {
        unsafe { unity_resolve_string_get_length(self.ptr) }
    }
    
    pub fn clear(&self) {
        unsafe { unity_resolve_string_clear(self.ptr) }
    }
}

// Thread-safe wrapper for global operations
pub struct UnityResolveGlobal;

impl UnityResolveGlobal {
    pub fn get_assembly(name: &str) -> Option<Assembly> {
        let c_name = CString::new(name).ok()?;
        let assembly_ptr = unsafe { unity_resolve_get_assembly(c_name.as_ptr()) };
        
        if assembly_ptr.is_null() {
            None
        } else {
            Some(Assembly { ptr: assembly_ptr })
        }
    }
}

// ==================== Unity Types ====================

#[derive(Debug, Clone, Copy)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vector4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vector4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
    
    pub fn identity() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub center: Vector3,
    pub extents: Vector3,
}

impl Bounds {
    pub fn new(center: Vector3, extents: Vector3) -> Self {
        Self { center, extents }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    pub normal: Vector3,
    pub distance: f32,
}

impl Plane {
    pub fn new(normal: Vector3, distance: f32) -> Self {
        Self { normal, distance }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Ray {
    pub origin: Vector3,
    pub direction: Vector3,
}

impl Ray {
    pub fn new(origin: Vector3, direction: Vector3) -> Self {
        Self { origin, direction }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }
    
    pub fn white() -> Self {
        Self { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }
    }
    
    pub fn black() -> Self {
        Self { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }
    }
    
    pub fn red() -> Self {
        Self { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }
    }
    
    pub fn green() -> Self {
        Self { r: 0.0, g: 1.0, b: 0.0, a: 1.0 }
    }
    
    pub fn blue() -> Self {
        Self { r: 0.0, g: 0.0, b: 1.0, a: 1.0 }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Matrix4x4 {
    pub m: [[f32; 4]; 4],
}

impl Matrix4x4 {
    pub fn new() -> Self {
        Self { m: [[0.0; 4]; 4] }
    }
    
    pub fn identity() -> Self {
        let mut matrix = Self::new();
        matrix.m[0][0] = 1.0;
        matrix.m[1][1] = 1.0;
        matrix.m[2][2] = 1.0;
        matrix.m[3][3] = 1.0;
        matrix
    }
}

// ==================== Unity Objects ====================

pub struct GameObject {
    ptr: *mut ::std::ffi::c_void,
}

impl GameObject {
    pub fn find(name: &str) -> Option<Self> {
        let c_name = CString::new(name).ok()?;
        let ptr = unsafe { unity_resolve_gameobject_find(c_name.as_ptr()) };
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }
    
    pub fn find_with_tag(tag: &str) -> Vec<Self> {
        let c_tag = CString::new(tag).unwrap_or_default();
        let mut count = 0;
        let array_ptr = unsafe { unity_resolve_gameobject_find_with_tag(c_tag.as_ptr(), &mut count) };
        
        if array_ptr.is_null() || count == 0 {
            return Vec::new();
        }
        
        // Convert the C array to a Rust Vec
        let mut result = Vec::with_capacity(count as usize);
        for i in 0..count {
            unsafe {
                let obj_ptr = *array_ptr.offset(i as isize);
                result.push(Self { ptr: obj_ptr });
            }
        }
        
        // Free the allocated C array
        unsafe {
            unity_resolve_free_object_array(array_ptr);
        }
        
        result
    }
    
    pub fn get_transform(&self) -> Option<Transform> {
        let ptr = unsafe { unity_resolve_gameobject_get_transform(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(Transform { ptr })
        }
    }
    
    pub fn get_active(&self) -> bool {
        unsafe { unity_resolve_gameobject_get_active(self.ptr) }
    }
    
    pub fn set_active(&self, active: bool) {
        unsafe { unity_resolve_gameobject_set_active(self.ptr, active) }
    }
}

pub struct Camera {
    ptr: *mut ::std::ffi::c_void,
}

impl Camera {
    pub fn get_main() -> Option<Self> {
        let ptr = unsafe { unity_resolve_camera_get_main() };
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }
    
    pub fn get_current() -> Option<Self> {
        let ptr = unsafe { unity_resolve_camera_get_current() };
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }
    
    pub fn get_all_count() -> i32 {
        unsafe { unity_resolve_camera_get_all_count() }
    }
    
    pub fn world_to_screen_point(&self, world_pos: Vector3) -> Vector3 {
        let mut screen_x = 0.0;
        let mut screen_y = 0.0;
        let mut screen_z = 0.0;
        
        unsafe {
            unity_resolve_camera_world_to_screen_point(
                self.ptr,
                world_pos.x, world_pos.y, world_pos.z,
                &mut screen_x, &mut screen_y, &mut screen_z
            );
        }
        
        Vector3::new(screen_x, screen_y, screen_z)
    }
    
    pub fn screen_to_world_point(&self, screen_pos: Vector3) -> Vector3 {
        let mut world_x = 0.0;
        let mut world_y = 0.0;
        let mut world_z = 0.0;
        
        unsafe {
            unity_resolve_camera_screen_to_world_point(
                self.ptr,
                screen_pos.x, screen_pos.y, screen_pos.z,
                &mut world_x, &mut world_y, &mut world_z
            );
        }
        
        Vector3::new(world_x, world_y, world_z)
    }
    
    pub fn get_fov(&self) -> f32 {
        unsafe { unity_resolve_camera_get_fov(self.ptr) }
    }
    
    pub fn set_fov(&self, fov: f32) {
        unsafe { unity_resolve_camera_set_fov(self.ptr, fov) }
    }
}

pub struct Transform {
    ptr: *mut ::std::ffi::c_void,
}

impl Transform {
    pub fn get_position(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_transform_get_position(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn set_position(&self, position: Vector3) {
        unsafe {
            unity_resolve_transform_set_position(self.ptr, position.x, position.y, position.z);
        }
    }
    
    pub fn get_rotation(&self) -> Quaternion {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        let mut w = 0.0;
        
        unsafe {
            unity_resolve_transform_get_rotation(self.ptr, &mut x, &mut y, &mut z, &mut w);
        }
        
        Quaternion::new(x, y, z, w)
    }
    
    pub fn set_rotation(&self, rotation: Quaternion) {
        unsafe {
            unity_resolve_transform_set_rotation(self.ptr, rotation.x, rotation.y, rotation.z, rotation.w);
        }
    }
    
    pub fn get_local_scale(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_transform_get_local_scale(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn set_local_scale(&self, scale: Vector3) {
        unsafe {
            unity_resolve_transform_set_local_scale(self.ptr, scale.x, scale.y, scale.z);
        }
    }
    
    pub fn get_child_count(&self) -> i32 {
        unsafe { unity_resolve_transform_get_child_count(self.ptr) }
    }
    
    pub fn get_child(&self, index: i32) -> Option<Transform> {
        let ptr = unsafe { unity_resolve_transform_get_child(self.ptr, index) };
        if ptr.is_null() {
            None
        } else {
            Some(Transform { ptr })
        }
    }
    
    pub fn get_parent(&self) -> Option<Transform> {
        let ptr = unsafe { unity_resolve_transform_get_parent(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(Transform { ptr })
        }
    }
}

// ==================== Helper Functions ====================

/// Helper functions for preparing arguments for Unity method calls
pub mod boxing {
    use super::*;
    
    /// RAII wrapper for boxed Unity values
    pub struct BoxedValue {
        ptr: *mut ::std::ffi::c_void,
    }
    
    impl BoxedValue {
        pub fn as_ptr(&self) -> *mut ::std::ffi::c_void {
            self.ptr
        }
    }
    
    /// Box an integer value for Unity method calls
    pub fn box_int(value: i32) -> BoxedValue {
        BoxedValue {
            ptr: unsafe { unity_resolve_box_value_int(value) }
        }
    }
    
    /// Box a float value for Unity method calls
    pub fn box_float(value: f32) -> BoxedValue {
        BoxedValue {
            ptr: unsafe { unity_resolve_box_value_float(value) }
        }
    }
    
    /// Box a boolean value for Unity method calls
    pub fn box_bool(value: bool) -> BoxedValue {
        BoxedValue {
            ptr: unsafe { unity_resolve_box_value_bool(value) }
        }
    }
    
    /// Legacy functions for backward compatibility
    pub fn box_int_raw(value: i32) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_box_value_int(value) }
    }
    
    pub fn box_float_raw(value: f32) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_box_value_float(value) }
    }
    
    pub fn box_bool_raw(value: bool) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_box_value_bool(value) }
    }
}

// ==================== Utility Classes ====================

pub struct Time;

impl Time {
    pub fn get_time() -> f32 {
        unsafe { unity_resolve_time_get_time() }
    }
    
    pub fn get_delta_time() -> f32 {
        unsafe { unity_resolve_time_get_delta_time() }
    }
    
    pub fn get_time_scale() -> f32 {
        unsafe { unity_resolve_time_get_time_scale() }
    }
    
    pub fn set_time_scale(scale: f32) {
        unsafe { unity_resolve_time_set_time_scale(scale) }
    }
}

pub struct Screen;

impl Screen {
    pub fn get_width() -> i32 {
        unsafe { unity_resolve_screen_get_width() }
    }
    
    pub fn get_height() -> i32 {
        unsafe { unity_resolve_screen_get_height() }
    }
}

// ==================== Additional Unity Types ====================

pub struct Physics;

impl Physics {
    pub fn linecast(start: Vector3, end: Vector3) -> bool {
        unsafe {
            unity_resolve_physics_linecast(
                start.x, start.y, start.z,
                end.x, end.y, end.z
            )
        }
    }
    
    pub fn raycast(origin: Vector3, direction: Vector3, max_distance: f32) -> bool {
        unsafe {
            unity_resolve_physics_raycast(
                origin.x, origin.y, origin.z,
                direction.x, direction.y, direction.z,
                max_distance
            )
        }
    }
    
    pub fn ignore_collision(collider1: *mut ::std::ffi::c_void, collider2: *mut ::std::ffi::c_void) {
        unsafe {
            unity_resolve_physics_ignore_collision(collider1, collider2);
        }
    }
}

pub struct LayerMask;

impl LayerMask {
    pub fn name_to_layer(layer_name: &str) -> i32 {
        let c_name = CString::new(layer_name).unwrap_or_default();
        unsafe { unity_resolve_layermask_name_to_layer(c_name.as_ptr()) }
    }
    
    pub fn layer_to_name(layer: i32) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_layermask_layer_to_name(layer) };
        if name_ptr.is_null() {
            return None;
        }
        
        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
}

pub struct Rigidbody {
    ptr: *mut ::std::ffi::c_void,
}

impl Rigidbody {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_velocity(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_rigidbody_get_velocity(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn set_velocity(&self, velocity: Vector3) {
        unsafe {
            unity_resolve_rigidbody_set_velocity(self.ptr, velocity.x, velocity.y, velocity.z);
        }
    }
    
    pub fn get_detect_collisions(&self) -> bool {
        unsafe { unity_resolve_rigidbody_get_detect_collisions(self.ptr) }
    }
    
    pub fn set_detect_collisions(&self, value: bool) {
        unsafe { unity_resolve_rigidbody_set_detect_collisions(self.ptr, value) }
    }
}

pub struct Collider {
    ptr: *mut ::std::ffi::c_void,
}

impl Collider {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_bounds_center(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_collider_get_bounds_center(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn get_bounds_extents(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_collider_get_bounds_extents(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
}

pub struct Behaviour {
    ptr: *mut ::std::ffi::c_void,
}

impl Behaviour {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_enabled(&self) -> bool {
        unsafe { unity_resolve_behaviour_get_enabled(self.ptr) }
    }
    
    pub fn set_enabled(&self, enabled: bool) {
        unsafe { unity_resolve_behaviour_set_enabled(self.ptr, enabled) }
    }
}

pub struct Animator {
    ptr: *mut ::std::ffi::c_void,
}

impl Animator {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_bone_transform(&self, bone_id: i32) -> Option<Transform> {
        let ptr = unsafe { unity_resolve_animator_get_bone_transform(self.ptr, bone_id) };
        if ptr.is_null() {
            None
        } else {
            Some(Transform { ptr })
        }
    }
}

pub struct Component {
    ptr: *mut ::std::ffi::c_void,
}

impl Component {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_transform(&self) -> Option<Transform> {
        let ptr = unsafe { unity_resolve_component_get_transform(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(Transform { ptr })
        }
    }
    
    pub fn get_gameobject(&self) -> Option<GameObject> {
        let ptr = unsafe { unity_resolve_component_get_gameobject(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(GameObject { ptr })
        }
    }
    
    pub fn get_tag(&self) -> Option<String> {
        let tag_ptr = unsafe { unity_resolve_component_get_tag(self.ptr) };
        if tag_ptr.is_null() {
            return None;
        }
        
        unsafe {
            let c_str = CStr::from_ptr(tag_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
}

pub struct UnityObject {
    ptr: *mut ::std::ffi::c_void,
}

impl UnityObject {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_object_get_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }
        
        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
    
    pub fn instantiate(&self) -> Option<UnityObject> {
        let ptr = unsafe { unity_resolve_object_instantiate(self.ptr) };
        if ptr.is_null() {
            None
        } else {
            Some(UnityObject { ptr })
        }
    }
    
    pub fn destroy(&self) {
        unsafe { unity_resolve_object_destroy(self.ptr) }
    }
}

// ==================== Extended Helper Functions ====================

impl Vector3 {
    pub fn normalize(&mut self) {
        unsafe {
            unity_resolve_vector3_normalize(&mut self.x, &mut self.y, &mut self.z);
        }
    }
    
    pub fn dot(&self, other: Vector3) -> f32 {
        unsafe {
            unity_resolve_vector3_dot(self.x, self.y, self.z, other.x, other.y, other.z)
        }
    }
    
    pub fn distance(&self, other: Vector3) -> f32 {
        unsafe {
            unity_resolve_vector3_distance(self.x, self.y, self.z, other.x, other.y, other.z)
        }
    }
}

impl Quaternion {
    pub fn from_euler(x: f32, y: f32, z: f32) -> Self {
        let mut qx = 0.0;
        let mut qy = 0.0;
        let mut qz = 0.0;
        let mut qw = 0.0;
        
        unsafe {
            unity_resolve_quaternion_euler(x, y, z, &mut qx, &mut qy, &mut qz, &mut qw);
        }
        
        Self::new(qx, qy, qz, qw)
    }
    
    pub fn to_euler(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_quaternion_to_euler(self.x, self.y, self.z, self.w, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn look_rotation(forward: Vector3) -> Self {
        let mut qx = 0.0;
        let mut qy = 0.0;
        let mut qz = 0.0;
        let mut qw = 0.0;
        
        unsafe {
            unity_resolve_quaternion_look_rotation(forward.x, forward.y, forward.z, &mut qx, &mut qy, &mut qz, &mut qw);
        }
        
        Self::new(qx, qy, qz, qw)
    }
}

// ==================== Additional Unity Object Types ====================

pub struct Mesh {
    ptr: *mut ::std::ffi::c_void,
}

impl Mesh {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_bounds(&self) -> Bounds {
        let mut center_x = 0.0;
        let mut center_y = 0.0;
        let mut center_z = 0.0;
        let mut extents_x = 0.0;
        let mut extents_y = 0.0;
        let mut extents_z = 0.0;
        
        unsafe {
            unity_resolve_mesh_get_bounds(
                self.ptr,
                &mut center_x, &mut center_y, &mut center_z,
                &mut extents_x, &mut extents_y, &mut extents_z
            );
        }
        
        Bounds::new(
            Vector3::new(center_x, center_y, center_z),
            Vector3::new(extents_x, extents_y, extents_z)
        )
    }
}

pub struct Renderer {
    ptr: *mut ::std::ffi::c_void,
}

impl Renderer {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_bounds(&self) -> Bounds {
        let mut center_x = 0.0;
        let mut center_y = 0.0;
        let mut center_z = 0.0;
        let mut extents_x = 0.0;
        let mut extents_y = 0.0;
        let mut extents_z = 0.0;
        
        unsafe {
            unity_resolve_renderer_get_bounds(
                self.ptr,
                &mut center_x, &mut center_y, &mut center_z,
                &mut extents_x, &mut extents_y, &mut extents_z
            );
        }
        
        Bounds::new(
            Vector3::new(center_x, center_y, center_z),
            Vector3::new(extents_x, extents_y, extents_z)
        )
    }
}

pub struct MonoBehaviour {
    ptr: *mut ::std::ffi::c_void,
}

impl MonoBehaviour {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    // MonoBehaviour inherits from Behaviour, so it has enabled functionality
    pub fn get_enabled(&self) -> bool {
        unsafe { unity_resolve_behaviour_get_enabled(self.ptr) }
    }
    
    pub fn set_enabled(&self, enabled: bool) {
        unsafe { unity_resolve_behaviour_set_enabled(self.ptr, enabled) }
    }
}

pub struct CapsuleCollider {
    ptr: *mut ::std::ffi::c_void,
}

impl CapsuleCollider {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_center(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_capsule_collider_get_center(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn get_direction(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_capsule_collider_get_direction(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn get_height(&self) -> f32 {
        unsafe { unity_resolve_capsule_collider_get_height(self.ptr) }
    }
    
    pub fn get_radius(&self) -> f32 {
        unsafe { unity_resolve_capsule_collider_get_radius(self.ptr) }
    }
}

pub struct BoxCollider {
    ptr: *mut ::std::ffi::c_void,
}

impl BoxCollider {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_center(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_box_collider_get_center(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
    
    pub fn get_size(&self) -> Vector3 {
        let mut x = 0.0;
        let mut y = 0.0;
        let mut z = 0.0;
        
        unsafe {
            unity_resolve_box_collider_get_size(self.ptr, &mut x, &mut y, &mut z);
        }
        
        Vector3::new(x, y, z)
    }
}

// ==================== C# System Types ====================

pub struct CsType {
    ptr: *mut ::std::ffi::c_void,
}

impl CsType {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
    
    pub fn get_name(&self) -> Option<String> {
        let name_ptr = unsafe { unity_resolve_type_get_name(self.ptr) };
        if name_ptr.is_null() {
            return None;
        }
        
        unsafe {
            let c_str = CStr::from_ptr(name_ptr);
            c_str.to_str().ok().map(|s| s.to_string())
        }
    }
    
    pub fn get_size(&self) -> i32 {
        unsafe { unity_resolve_type_get_size(self.ptr) }
    }
    
    pub fn get_cs_type(&self) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_type_get_cs_type(self.ptr) }
    }
}

pub struct FieldInfo {
    ptr: *mut ::std::ffi::c_void,
}

impl FieldInfo {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { ptr }
    }
}

pub struct UnityArray<T> {
    ptr: *mut ::std::ffi::c_void,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> UnityArray<T> {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { 
            ptr,
            _phantom: std::marker::PhantomData,
        }
    }
    
    pub fn create(element_class: *mut ::std::ffi::c_void, size: i32) -> Option<Self> {
        let ptr = unsafe { unity_resolve_array_new(element_class, size) };
        if ptr.is_null() {
            None
        } else {
            Some(Self::new(ptr))
        }
    }
    
    pub fn length(&self) -> i32 {
        unsafe { unity_resolve_array_get_length(self.ptr) }
    }
    
    pub fn get(&self, index: i32) -> *mut ::std::ffi::c_void {
        unsafe { unity_resolve_array_get_element(self.ptr, index) }
    }
    
    pub fn set(&self, index: i32, element: *mut ::std::ffi::c_void) {
        unsafe { unity_resolve_array_set_element(self.ptr, index, element) }
    }
}

pub struct List<T> {
    ptr: *mut ::std::ffi::c_void,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> List<T> {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { 
            ptr,
            _phantom: std::marker::PhantomData,
        }
    }
}

pub struct Dictionary<K, V> {
    ptr: *mut ::std::ffi::c_void,
    _phantom: std::marker::PhantomData<(K, V)>,
}

impl<K, V> Dictionary<K, V> {
    pub fn new(ptr: *mut ::std::ffi::c_void) -> Self {
        Self { 
            ptr,
            _phantom: std::marker::PhantomData,
        }
    }
}

// ==================== Assembly Loading (Mono Injection) ====================

pub struct AssemblyLoad {
    ptr: *mut ::std::ffi::c_void,
}

impl AssemblyLoad {
    pub fn new(path: &str, namespace: Option<&str>, class_name: Option<&str>, method_desc: Option<&str>) -> Option<Self> {
        let c_path = CString::new(path).ok()?;
        let c_namespace = namespace.and_then(|s| CString::new(s).ok());
        let c_class_name = class_name.and_then(|s| CString::new(s).ok());
        let c_method_desc = method_desc.and_then(|s| CString::new(s).ok());
        
        let ptr = unsafe {
            unity_resolve_assembly_load(
                c_path.as_ptr(),
                c_namespace.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                c_class_name.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
                c_method_desc.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
            )
        };
        
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }
}