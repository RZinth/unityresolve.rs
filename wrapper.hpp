#ifndef WRAPPER_HPP
#define WRAPPER_HPP

// Platform detection for bindgen
#ifdef _WIN32
    #define WINDOWS_MODE 1
    #define ANDROID_MODE 0
    #define LINUX_MODE 0
    #define IOS_MODE 0
    #define HARMONYOS_MODE 0
#elif defined(__ANDROID__)
    #define WINDOWS_MODE 0
    #define ANDROID_MODE 1
    #define LINUX_MODE 0
    #define IOS_MODE 0
    #define HARMONYOS_MODE 0
#elif defined(__linux__)
    #define WINDOWS_MODE 0
    #define ANDROID_MODE 0
    #define LINUX_MODE 1
    #define IOS_MODE 0
    #define HARMONYOS_MODE 0
#elif defined(__APPLE__)
    #define WINDOWS_MODE 0
    #define ANDROID_MODE 0
    #define LINUX_MODE 0
    #define IOS_MODE 1
    #define HARMONYOS_MODE 0
#else
    #define WINDOWS_MODE 0
    #define ANDROID_MODE 0
    #define LINUX_MODE 0
    #define IOS_MODE 0
    #define HARMONYOS_MODE 0
#endif

// Include the main header
#include "UnityResolve.hpp"

// C wrapper functions for easier Rust interop
extern "C" {
    // Initialize UnityResolve
    void unity_resolve_init(void* hmodule, int mode);
    
    // Thread management
    void unity_resolve_thread_attach();
    void unity_resolve_thread_detach();
    
    // Assembly operations
    void* unity_resolve_get_assembly(const char* name);
    
    // Basic utility functions that are easier to call from Rust
    const char* unity_resolve_get_assembly_name(void* assembly);
    int unity_resolve_get_assembly_class_count(void* assembly);
    void* unity_resolve_get_assembly_class(void* assembly, int index);
    
    // Class operations
    const char* unity_resolve_get_class_name(void* klass);
    const char* unity_resolve_get_class_namespace(void* klass);
    const char* unity_resolve_get_class_parent(void* klass);
    int unity_resolve_get_class_field_count(void* klass);
    int unity_resolve_get_class_method_count(void* klass);
    
    // Field operations
    void* unity_resolve_get_class_field(void* klass, int index);
    const char* unity_resolve_get_field_name(void* field);
    int unity_resolve_get_field_offset(void* field);
    bool unity_resolve_is_field_static(void* field);
    
    // Method operations
    void* unity_resolve_get_class_method(void* klass, int index);
    const char* unity_resolve_get_method_name(void* method);
    bool unity_resolve_is_method_static(void* method);
    void* unity_resolve_get_method_function_ptr(void* method);
    
    // String operations
    void* unity_resolve_string_new(const char* str);
    const char* unity_resolve_string_to_cstr(void* unity_string);
    int unity_resolve_string_to_buffer(void* unity_string, char* buffer, int buffer_size);
    
    // Dump functionality
    void unity_resolve_dump_to_file(const char* path);
    
    // ==================== Unity Object Operations ====================
    
    // GameObject operations
    void* unity_resolve_gameobject_find(const char* name);
    void** unity_resolve_gameobject_find_with_tag(const char* tag, int* count);
    void* unity_resolve_gameobject_get_transform(void* gameobject);
    bool unity_resolve_gameobject_get_active(void* gameobject);
    void unity_resolve_gameobject_set_active(void* gameobject, bool active);
    
    // Camera operations
    void* unity_resolve_camera_get_main();
    void* unity_resolve_camera_get_current();
    int unity_resolve_camera_get_all_count();
    void unity_resolve_camera_world_to_screen_point(void* camera, float world_x, float world_y, float world_z, float* screen_x, float* screen_y, float* screen_z);
    void unity_resolve_camera_screen_to_world_point(void* camera, float screen_x, float screen_y, float screen_z, float* world_x, float* world_y, float* world_z);
    float unity_resolve_camera_get_fov(void* camera);
    void unity_resolve_camera_set_fov(void* camera, float fov);
    
    // Transform operations
    void unity_resolve_transform_get_position(void* transform, float* x, float* y, float* z);
    void unity_resolve_transform_set_position(void* transform, float x, float y, float z);
    void unity_resolve_transform_get_rotation(void* transform, float* x, float* y, float* z, float* w);
    void unity_resolve_transform_set_rotation(void* transform, float x, float y, float z, float w);
    void unity_resolve_transform_get_local_scale(void* transform, float* x, float* y, float* z);
    void unity_resolve_transform_set_local_scale(void* transform, float x, float y, float z);
    int unity_resolve_transform_get_child_count(void* transform);
    void* unity_resolve_transform_get_child(void* transform, int index);
    void* unity_resolve_transform_get_parent(void* transform);
    
    // Object creation and finding
    void* unity_resolve_class_new_instance(void* klass);
    void** unity_resolve_class_find_objects_by_type(void* klass, int* count);
    void unity_resolve_free_object_array(void** array);
    
    // Field value operations
    int unity_resolve_field_get_value_int(void* field, void* instance);
    void unity_resolve_field_set_value_int(void* field, void* instance, int value);
    float unity_resolve_field_get_value_float(void* field, void* instance);
    void unity_resolve_field_set_value_float(void* field, void* instance, float value);
    bool unity_resolve_field_get_value_bool(void* field, void* instance);
    void unity_resolve_field_set_value_bool(void* field, void* instance, bool value);
    void* unity_resolve_field_get_value_object(void* field, void* instance);
    void unity_resolve_field_set_value_object(void* field, void* instance, void* value);
    
    // Method invocation
    void* unity_resolve_method_invoke_no_args(void* method, void* instance);
    void* unity_resolve_method_invoke_one_arg(void* method, void* instance, void* arg1);
    
    // Time operations
    float unity_resolve_time_get_time();
    float unity_resolve_time_get_delta_time();
    float unity_resolve_time_get_time_scale();
    void unity_resolve_time_set_time_scale(float scale);
    
    // Screen operations
    int unity_resolve_screen_get_width();
    int unity_resolve_screen_get_height();
    
    // Physics operations
    bool unity_resolve_physics_linecast(float start_x, float start_y, float start_z, float end_x, float end_y, float end_z);
    bool unity_resolve_physics_raycast(float origin_x, float origin_y, float origin_z, float dir_x, float dir_y, float dir_z, float max_distance);
    void unity_resolve_physics_ignore_collision(void* collider1, void* collider2);
    
    // LayerMask operations
    int unity_resolve_layermask_name_to_layer(const char* layer_name);
    const char* unity_resolve_layermask_layer_to_name(int layer);
    
    // Rigidbody operations
    void unity_resolve_rigidbody_get_velocity(void* rigidbody, float* x, float* y, float* z);
    void unity_resolve_rigidbody_set_velocity(void* rigidbody, float x, float y, float z);
    bool unity_resolve_rigidbody_get_detect_collisions(void* rigidbody);
    void unity_resolve_rigidbody_set_detect_collisions(void* rigidbody, bool value);
    
    // Collider operations
    void unity_resolve_collider_get_bounds_center(void* collider, float* x, float* y, float* z);
    void unity_resolve_collider_get_bounds_extents(void* collider, float* x, float* y, float* z);
    
    // Behaviour operations
    bool unity_resolve_behaviour_get_enabled(void* behaviour);
    void unity_resolve_behaviour_set_enabled(void* behaviour, bool enabled);
    
    // Animator operations
    void* unity_resolve_animator_get_bone_transform(void* animator, int bone_id);
    
    // Component operations
    void* unity_resolve_component_get_transform(void* component);
    void* unity_resolve_component_get_gameobject(void* component);
    const char* unity_resolve_component_get_tag(void* component);
    
    // Object operations (Unity Object)
    const char* unity_resolve_object_get_name(void* object);
    void* unity_resolve_object_instantiate(void* original);
    void unity_resolve_object_destroy(void* object);
    
    // Array operations
    void* unity_resolve_array_new(void* element_class, int size);
    int unity_resolve_array_get_length(void* array);
    void* unity_resolve_array_get_element(void* array, int index);
    void unity_resolve_array_set_element(void* array, int index, void* element);
    
    // String operations (extended)
    int unity_resolve_string_get_length(void* unity_string);
    void unity_resolve_string_clear(void* unity_string);
    
    // Vector operations
    void unity_resolve_vector3_normalize(float* x, float* y, float* z);
    float unity_resolve_vector3_dot(float x1, float y1, float z1, float x2, float y2, float z2);
    float unity_resolve_vector3_distance(float x1, float y1, float z1, float x2, float y2, float z2);
    
    // Quaternion operations
    void unity_resolve_quaternion_euler(float x, float y, float z, float* qx, float* qy, float* qz, float* qw);
    void unity_resolve_quaternion_to_euler(float qx, float qy, float qz, float qw, float* x, float* y, float* z);
    void unity_resolve_quaternion_look_rotation(float forward_x, float forward_y, float forward_z, float* qx, float* qy, float* qz, float* qw);
    
    // Mesh operations
    void* unity_resolve_mesh_get_bounds(void* mesh, float* center_x, float* center_y, float* center_z, float* extents_x, float* extents_y, float* extents_z);
    
    // Renderer operations  
    void* unity_resolve_renderer_get_bounds(void* renderer, float* center_x, float* center_y, float* center_z, float* extents_x, float* extents_y, float* extents_z);
    
    // CapsuleCollider operations
    void unity_resolve_capsule_collider_get_center(void* collider, float* x, float* y, float* z);
    void unity_resolve_capsule_collider_get_direction(void* collider, float* x, float* y, float* z);
    float unity_resolve_capsule_collider_get_height(void* collider);
    float unity_resolve_capsule_collider_get_radius(void* collider);
    
    // BoxCollider operations
    void unity_resolve_box_collider_get_center(void* collider, float* x, float* y, float* z);
    void unity_resolve_box_collider_get_size(void* collider, float* x, float* y, float* z);
    
    // Static field operations
    void unity_resolve_field_get_static_value_int(void* field, int* value);
    void unity_resolve_field_set_static_value_int(void* field, int value);
    void unity_resolve_field_get_static_value_float(void* field, float* value);
    void unity_resolve_field_set_static_value_float(void* field, float value);
    void unity_resolve_field_get_static_value_bool(void* field, bool* value);
    void unity_resolve_field_set_static_value_bool(void* field, bool value);
    void unity_resolve_field_get_static_value_object(void* field, void** value);
    void unity_resolve_field_set_static_value_object(void* field, void* value);
    
    // Method argument information
    int unity_resolve_method_get_arg_count(void* method);
    void* unity_resolve_method_get_arg(void* method, int index);
    const char* unity_resolve_method_arg_get_name(void* arg);
    const char* unity_resolve_method_arg_get_type_name(void* arg);
    
    // Assembly loading (Mono injection)
    void* unity_resolve_assembly_load(const char* path, const char* namespace_name, const char* class_name, const char* method_desc);
    
    // Runtime method invocation with multiple arguments
    void* unity_resolve_method_runtime_invoke(void* method, void* instance, void** args, int arg_count);
    
    // Method compilation (for Mono)
    void unity_resolve_method_compile(void* method);
    
    // Type operations
    const char* unity_resolve_type_get_name(void* type);
    int unity_resolve_type_get_size(void* type);
    void* unity_resolve_type_get_cs_type(void* type);
    
    // Helper functions for argument preparation
    void* unity_resolve_box_value_int(int value);
    void* unity_resolve_box_value_float(float value);
    void* unity_resolve_box_value_bool(bool value);
    
    // Simplified runtime invoke with variadic arguments
    void* unity_resolve_method_invoke_with_args(void* method, void* instance, int arg_count, ...);
}

#endif // WRAPPER_HPP