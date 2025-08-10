#include "wrapper.hpp"
#include <cstring>
#include <cstdarg>

extern "C" {
    void unity_resolve_init(void* hmodule, int mode) {
        UnityResolve::Init(hmodule, static_cast<UnityResolve::Mode>(mode));
    }
    
    void unity_resolve_thread_attach() {
        UnityResolve::ThreadAttach();
    }
    
    void unity_resolve_thread_detach() {
        UnityResolve::ThreadDetach();
    }
    
    void* unity_resolve_get_assembly(const char* name) {
        return UnityResolve::Get(std::string(name));
    }
    
    const char* unity_resolve_get_assembly_name(void* assembly) {
        if (!assembly) return nullptr;
        auto* asm_ptr = static_cast<UnityResolve::Assembly*>(assembly);
        return asm_ptr->name.c_str();
    }
    
    int unity_resolve_get_assembly_class_count(void* assembly) {
        if (!assembly) return 0;
        auto* asm_ptr = static_cast<UnityResolve::Assembly*>(assembly);
        return static_cast<int>(asm_ptr->classes.size());
    }
    
    void* unity_resolve_get_assembly_class(void* assembly, int index) {
        if (!assembly) return nullptr;
        auto* asm_ptr = static_cast<UnityResolve::Assembly*>(assembly);
        if (index < 0 || index >= static_cast<int>(asm_ptr->classes.size())) {
            return nullptr;
        }
        return asm_ptr->classes[index];
    }
    
    const char* unity_resolve_get_class_name(void* klass) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return class_ptr->name.c_str();
    }
    
    const char* unity_resolve_get_class_namespace(void* klass) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return class_ptr->namespaze.c_str();
    }
    
    const char* unity_resolve_get_class_parent(void* klass) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return class_ptr->parent.c_str();
    }
    
    int unity_resolve_get_class_field_count(void* klass) {
        if (!klass) return 0;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return static_cast<int>(class_ptr->fields.size());
    }
    
    int unity_resolve_get_class_method_count(void* klass) {
        if (!klass) return 0;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return static_cast<int>(class_ptr->methods.size());
    }
    
    void* unity_resolve_get_class_field(void* klass, int index) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        if (index < 0 || index >= static_cast<int>(class_ptr->fields.size())) {
            return nullptr;
        }
        return class_ptr->fields[index];
    }
    
    const char* unity_resolve_get_field_name(void* field) {
        if (!field) return nullptr;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        return field_ptr->name.c_str();
    }
    
    int unity_resolve_get_field_offset(void* field) {
        if (!field) return -1;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        return field_ptr->offset;
    }
    
    bool unity_resolve_is_field_static(void* field) {
        if (!field) return false;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        return field_ptr->static_field;
    }
    
    void* unity_resolve_get_class_method(void* klass, int index) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        if (index < 0 || index >= static_cast<int>(class_ptr->methods.size())) {
            return nullptr;
        }
        return class_ptr->methods[index];
    }
    
    const char* unity_resolve_get_method_name(void* method) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return method_ptr->name.c_str();
    }
    
    bool unity_resolve_is_method_static(void* method) {
        if (!method) return false;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return method_ptr->static_function;
    }
    
    void* unity_resolve_get_method_function_ptr(void* method) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return method_ptr->function;
    }
    
    void* unity_resolve_string_new(const char* str) {
        if (!str) return nullptr;
        return UnityResolve::UnityType::String::New(std::string(str));
    }
    
    const char* unity_resolve_string_to_cstr(void* unity_string) {
        if (!unity_string) return nullptr;
        auto* str_ptr = static_cast<UnityResolve::UnityType::String*>(unity_string);
        // Use thread_local to avoid race conditions
        static thread_local std::string temp_str;
        temp_str = str_ptr->ToString();
        return temp_str.c_str();
    }
    
    // Thread-safe string conversion with user-provided buffer
    int unity_resolve_string_to_buffer(void* unity_string, char* buffer, int buffer_size) {
        if (!unity_string || !buffer || buffer_size <= 0) return -1;
        
        auto* str_ptr = static_cast<UnityResolve::UnityType::String*>(unity_string);
        std::string temp_str = str_ptr->ToString();
        
        if (static_cast<int>(temp_str.length()) >= buffer_size) {
            return -1; // Buffer too small
        }
        
        strcpy_s(buffer, buffer_size, temp_str.c_str());
        return static_cast<int>(temp_str.length());
    }
    
    void unity_resolve_dump_to_file(const char* path) {
        if (!path) return;
        UnityResolve::DumpToFile(std::string(path));
    }

    // ==================== Unity Object Operations ====================
    
    // GameObject operations
    void* unity_resolve_gameobject_find(const char* name) {
        if (!name) return nullptr;
        return UnityResolve::UnityType::GameObject::Find(std::string(name));
    }
    
    void** unity_resolve_gameobject_find_with_tag(const char* tag, int* count) {
        if (!tag || !count) return nullptr;
        auto objects = UnityResolve::UnityType::GameObject::FindGameObjectsWithTag(std::string(tag));
        *count = static_cast<int>(objects.size());
        
        if (objects.empty()) return nullptr;
        
        // Allocate array to hold all GameObject pointers
        void** result = new void*[objects.size()];
        for (size_t i = 0; i < objects.size(); i++) {
            result[i] = objects[i];
        }
        return result;
    }
    
    void* unity_resolve_gameobject_get_transform(void* gameobject) {
        if (!gameobject) return nullptr;
        auto* go = static_cast<UnityResolve::UnityType::GameObject*>(gameobject);
        return go->GetTransform();
    }
    
    bool unity_resolve_gameobject_get_active(void* gameobject) {
        if (!gameobject) return false;
        auto* go = static_cast<UnityResolve::UnityType::GameObject*>(gameobject);
        return go->GetActive();
    }
    
    void unity_resolve_gameobject_set_active(void* gameobject, bool active) {
        if (!gameobject) return;
        auto* go = static_cast<UnityResolve::UnityType::GameObject*>(gameobject);
        go->SetActive(active);
    }
    
    // Camera operations
    void* unity_resolve_camera_get_main() {
        return UnityResolve::UnityType::Camera::GetMain();
    }
    
    void* unity_resolve_camera_get_current() {
        return UnityResolve::UnityType::Camera::GetCurrent();
    }
    
    int unity_resolve_camera_get_all_count() {
        return UnityResolve::UnityType::Camera::GetAllCount();
    }
    
    void unity_resolve_camera_world_to_screen_point(void* camera, float world_x, float world_y, float world_z, float* screen_x, float* screen_y, float* screen_z) {
        if (!camera || !screen_x || !screen_y || !screen_z) return;
        auto* cam = static_cast<UnityResolve::UnityType::Camera*>(camera);
        auto result = cam->WorldToScreenPoint(UnityResolve::UnityType::Vector3(world_x, world_y, world_z));
        *screen_x = result.x;
        *screen_y = result.y;
        *screen_z = result.z;
    }
    
    void unity_resolve_camera_screen_to_world_point(void* camera, float screen_x, float screen_y, float screen_z, float* world_x, float* world_y, float* world_z) {
        if (!camera || !world_x || !world_y || !world_z) return;
        auto* cam = static_cast<UnityResolve::UnityType::Camera*>(camera);
        auto result = cam->ScreenToWorldPoint(UnityResolve::UnityType::Vector3(screen_x, screen_y, screen_z));
        *world_x = result.x;
        *world_y = result.y;
        *world_z = result.z;
    }
    
    float unity_resolve_camera_get_fov(void* camera) {
        if (!camera) return 0.0f;
        auto* cam = static_cast<UnityResolve::UnityType::Camera*>(camera);
        return cam->GetFoV();
    }
    
    void unity_resolve_camera_set_fov(void* camera, float fov) {
        if (!camera) return;
        auto* cam = static_cast<UnityResolve::UnityType::Camera*>(camera);
        cam->SetFoV(fov);
    }
    
    // Transform operations
    void unity_resolve_transform_get_position(void* transform, float* x, float* y, float* z) {
        if (!transform || !x || !y || !z) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        auto pos = t->GetPosition();
        *x = pos.x;
        *y = pos.y;
        *z = pos.z;
    }
    
    void unity_resolve_transform_set_position(void* transform, float x, float y, float z) {
        if (!transform) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        t->SetPosition(UnityResolve::UnityType::Vector3(x, y, z));
    }
    
    void unity_resolve_transform_get_rotation(void* transform, float* x, float* y, float* z, float* w) {
        if (!transform || !x || !y || !z || !w) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        auto rot = t->GetRotation();
        *x = rot.x;
        *y = rot.y;
        *z = rot.z;
        *w = rot.w;
    }
    
    void unity_resolve_transform_set_rotation(void* transform, float x, float y, float z, float w) {
        if (!transform) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        t->SetRotation(UnityResolve::UnityType::Quaternion(x, y, z, w));
    }
    
    void unity_resolve_transform_get_local_scale(void* transform, float* x, float* y, float* z) {
        if (!transform || !x || !y || !z) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        auto scale = t->GetLocalScale();
        *x = scale.x;
        *y = scale.y;
        *z = scale.z;
    }
    
    void unity_resolve_transform_set_local_scale(void* transform, float x, float y, float z) {
        if (!transform) return;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        t->SetLocalScale(UnityResolve::UnityType::Vector3(x, y, z));
    }
    
    int unity_resolve_transform_get_child_count(void* transform) {
        if (!transform) return 0;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        return t->GetChildCount();
    }
    
    void* unity_resolve_transform_get_child(void* transform, int index) {
        if (!transform) return nullptr;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        return t->GetChild(index);
    }
    
    void* unity_resolve_transform_get_parent(void* transform) {
        if (!transform) return nullptr;
        auto* t = static_cast<UnityResolve::UnityType::Transform*>(transform);
        return t->GetParent();
    }
    
    // Object creation and finding
    void* unity_resolve_class_new_instance(void* klass) {
        if (!klass) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        return class_ptr->New<void*>();
    }
    
    void** unity_resolve_class_find_objects_by_type(void* klass, int* count) {
        if (!klass || !count) return nullptr;
        auto* class_ptr = static_cast<UnityResolve::Class*>(klass);
        auto objects = class_ptr->FindObjectsByType<void*>();
        *count = static_cast<int>(objects.size());
        
        if (objects.empty()) return nullptr;
        
        // Allocate array to hold all object pointers
        void** result = new void*[objects.size()];
        for (size_t i = 0; i < objects.size(); i++) {
            result[i] = objects[i];
        }
        return result;
    }
    
    // Free the array allocated by unity_resolve_class_find_objects_by_type
    void unity_resolve_free_object_array(void** array) {
        if (array) {
            delete[] array;
        }
    }
    
    // Field value operations
    int unity_resolve_field_get_value_int(void* field, void* instance) {
        if (!field) return 0;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        return class_ptr->GetValue<int>(instance, field_ptr->name);
    }
    
    void unity_resolve_field_set_value_int(void* field, void* instance, int value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        class_ptr->SetValue<int>(instance, field_ptr->name, value);
    }
    
    float unity_resolve_field_get_value_float(void* field, void* instance) {
        if (!field) return 0.0f;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        return class_ptr->GetValue<float>(instance, field_ptr->name);
    }
    
    void unity_resolve_field_set_value_float(void* field, void* instance, float value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        class_ptr->SetValue<float>(instance, field_ptr->name, value);
    }
    
    bool unity_resolve_field_get_value_bool(void* field, void* instance) {
        if (!field) return false;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        return class_ptr->GetValue<bool>(instance, field_ptr->name);
    }
    
    void unity_resolve_field_set_value_bool(void* field, void* instance, bool value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        class_ptr->SetValue<bool>(instance, field_ptr->name, value);
    }
    
    void* unity_resolve_field_get_value_object(void* field, void* instance) {
        if (!field) return nullptr;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        return class_ptr->GetValue<void*>(instance, field_ptr->name);
    }
    
    void unity_resolve_field_set_value_object(void* field, void* instance, void* value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        auto* class_ptr = field_ptr->klass;
        class_ptr->SetValue<void*>(instance, field_ptr->name, value);
    }
    
    // Method invocation
    void* unity_resolve_method_invoke_no_args(void* method, void* instance) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return method_ptr->Invoke<void*>(instance);
    }
    
    void* unity_resolve_method_invoke_one_arg(void* method, void* instance, void* arg1) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return method_ptr->Invoke<void*>(instance, arg1);
    }
    
    // Time operations
    float unity_resolve_time_get_time() {
        return UnityResolve::UnityType::Time::GetTime();
    }
    
    float unity_resolve_time_get_delta_time() {
        return UnityResolve::UnityType::Time::GetDeltaTime();
    }
    
    float unity_resolve_time_get_time_scale() {
        return UnityResolve::UnityType::Time::GetTimeScale();
    }
    
    void unity_resolve_time_set_time_scale(float scale) {
        UnityResolve::UnityType::Time::SetTimeScale(scale);
    }
    
    // Screen operations
    int unity_resolve_screen_get_width() {
        return UnityResolve::UnityType::Screen::get_width();
    }
    
    int unity_resolve_screen_get_height() {
        return UnityResolve::UnityType::Screen::get_height();
    }
    
    // Physics operations
    bool unity_resolve_physics_linecast(float start_x, float start_y, float start_z, float end_x, float end_y, float end_z) {
        return UnityResolve::UnityType::Physics::Linecast(
            UnityResolve::UnityType::Vector3(start_x, start_y, start_z),
            UnityResolve::UnityType::Vector3(end_x, end_y, end_z)
        );
    }
    
    bool unity_resolve_physics_raycast(float origin_x, float origin_y, float origin_z, float dir_x, float dir_y, float dir_z, float max_distance) {
        return UnityResolve::UnityType::Physics::Raycast(
            UnityResolve::UnityType::Vector3(origin_x, origin_y, origin_z),
            UnityResolve::UnityType::Vector3(dir_x, dir_y, dir_z),
            max_distance
        );
    }
    
    void unity_resolve_physics_ignore_collision(void* collider1, void* collider2) {
        if (!collider1 || !collider2) return;
        UnityResolve::UnityType::Physics::IgnoreCollision(
            static_cast<UnityResolve::UnityType::Collider*>(collider1),
            static_cast<UnityResolve::UnityType::Collider*>(collider2)
        );
    }
    
    // LayerMask operations
    int unity_resolve_layermask_name_to_layer(const char* layer_name) {
        if (!layer_name) return 0;
        return UnityResolve::UnityType::LayerMask::NameToLayer(std::string(layer_name));
    }
    
    const char* unity_resolve_layermask_layer_to_name(int layer) {
        auto* str = UnityResolve::UnityType::LayerMask::LayerToName(layer);
        if (!str) return nullptr;
        static thread_local std::string temp_str;
        temp_str = str->ToString();
        return temp_str.c_str();
    }
    
    // Rigidbody operations
    void unity_resolve_rigidbody_get_velocity(void* rigidbody, float* x, float* y, float* z) {
        if (!rigidbody || !x || !y || !z) return;
        auto* rb = static_cast<UnityResolve::UnityType::Rigidbody*>(rigidbody);
        auto velocity = rb->GetVelocity();
        *x = velocity.x;
        *y = velocity.y;
        *z = velocity.z;
    }
    
    void unity_resolve_rigidbody_set_velocity(void* rigidbody, float x, float y, float z) {
        if (!rigidbody) return;
        auto* rb = static_cast<UnityResolve::UnityType::Rigidbody*>(rigidbody);
        rb->SetVelocity(UnityResolve::UnityType::Vector3(x, y, z));
    }
    
    bool unity_resolve_rigidbody_get_detect_collisions(void* rigidbody) {
        if (!rigidbody) return false;
        auto* rb = static_cast<UnityResolve::UnityType::Rigidbody*>(rigidbody);
        return rb->GetDetectCollisions();
    }
    
    void unity_resolve_rigidbody_set_detect_collisions(void* rigidbody, bool value) {
        if (!rigidbody) return;
        auto* rb = static_cast<UnityResolve::UnityType::Rigidbody*>(rigidbody);
        rb->SetDetectCollisions(value);
    }
    
    // Collider operations
    void unity_resolve_collider_get_bounds_center(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* col = static_cast<UnityResolve::UnityType::Collider*>(collider);
        auto bounds = col->GetBounds();
        *x = bounds.m_vCenter.x;
        *y = bounds.m_vCenter.y;
        *z = bounds.m_vCenter.z;
    }
    
    void unity_resolve_collider_get_bounds_extents(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* col = static_cast<UnityResolve::UnityType::Collider*>(collider);
        auto bounds = col->GetBounds();
        *x = bounds.m_vExtents.x;
        *y = bounds.m_vExtents.y;
        *z = bounds.m_vExtents.z;
    }
    
    // Behaviour operations
    bool unity_resolve_behaviour_get_enabled(void* behaviour) {
        if (!behaviour) return false;
        auto* beh = static_cast<UnityResolve::UnityType::Behaviour*>(behaviour);
        return beh->GetEnabled();
    }
    
    void unity_resolve_behaviour_set_enabled(void* behaviour, bool enabled) {
        if (!behaviour) return;
        auto* beh = static_cast<UnityResolve::UnityType::Behaviour*>(behaviour);
        beh->SetEnabled(enabled);
    }
    
    // Animator operations
    void* unity_resolve_animator_get_bone_transform(void* animator, int bone_id) {
        if (!animator) return nullptr;
        auto* anim = static_cast<UnityResolve::UnityType::Animator*>(animator);
        return anim->GetBoneTransform(static_cast<UnityResolve::UnityType::Animator::HumanBodyBones>(bone_id));
    }
    
    // Component operations
    void* unity_resolve_component_get_transform(void* component) {
        if (!component) return nullptr;
        auto* comp = static_cast<UnityResolve::UnityType::Component*>(component);
        return comp->GetTransform();
    }
    
    void* unity_resolve_component_get_gameobject(void* component) {
        if (!component) return nullptr;
        auto* comp = static_cast<UnityResolve::UnityType::Component*>(component);
        return comp->GetGameObject();
    }
    
    const char* unity_resolve_component_get_tag(void* component) {
        if (!component) return nullptr;
        auto* comp = static_cast<UnityResolve::UnityType::Component*>(component);
        auto* str = comp->GetTag();
        if (!str) return nullptr;
        static thread_local std::string temp_str;
        temp_str = str->ToString();
        return temp_str.c_str();
    }
    
    // Object operations (Unity Object)
    const char* unity_resolve_object_get_name(void* object) {
        if (!object) return nullptr;
        auto* obj = static_cast<UnityResolve::UnityType::UnityObject*>(object);
        auto* str = obj->GetName();
        if (!str) return nullptr;
        static thread_local std::string temp_str;
        temp_str = str->ToString();
        return temp_str.c_str();
    }
    
    void* unity_resolve_object_instantiate(void* original) {
        if (!original) return nullptr;
        auto* obj = static_cast<UnityResolve::UnityType::UnityObject*>(original);
        return UnityResolve::UnityType::UnityObject::Instantiate(obj);
    }
    
    void unity_resolve_object_destroy(void* object) {
        if (!object) return;
        auto* obj = static_cast<UnityResolve::UnityType::UnityObject*>(object);
        UnityResolve::UnityType::UnityObject::Destroy(obj);
    }
    
    // Array operations
    void* unity_resolve_array_new(void* element_class, int size) {
        if (!element_class) return nullptr;
        auto* klass = static_cast<UnityResolve::Class*>(element_class);
        return UnityResolve::UnityType::Array<void*>::New(klass, size);
    }
    
    int unity_resolve_array_get_length(void* array) {
        if (!array) return 0;
        auto* arr = static_cast<UnityResolve::UnityType::Array<void*>*>(array);
        return static_cast<int>(arr->max_length);
    }
    
    void* unity_resolve_array_get_element(void* array, int index) {
        if (!array) return nullptr;
        auto* arr = static_cast<UnityResolve::UnityType::Array<void*>*>(array);
        if (index < 0 || index >= static_cast<int>(arr->max_length)) return nullptr;
        return arr->At(index);
    }
    
    void unity_resolve_array_set_element(void* array, int index, void* element) {
        if (!array) return;
        auto* arr = static_cast<UnityResolve::UnityType::Array<void*>*>(array);
        if (index < 0 || index >= static_cast<int>(arr->max_length)) return;
        arr->At(index) = element;
    }
    
    // String operations (extended)
    int unity_resolve_string_get_length(void* unity_string) {
        if (!unity_string) return 0;
        auto* str = static_cast<UnityResolve::UnityType::String*>(unity_string);
        return str->m_stringLength;
    }
    
    void unity_resolve_string_clear(void* unity_string) {
        if (!unity_string) return;
        auto* str = static_cast<UnityResolve::UnityType::String*>(unity_string);
        str->Clear();
    }
    
    // Vector operations
    void unity_resolve_vector3_normalize(float* x, float* y, float* z) {
        if (!x || !y || !z) return;
        UnityResolve::UnityType::Vector3 vec(*x, *y, *z);
        auto normalized = vec.Normalize();
        *x = normalized.x;
        *y = normalized.y;
        *z = normalized.z;
    }
    
    float unity_resolve_vector3_dot(float x1, float y1, float z1, float x2, float y2, float z2) {
        UnityResolve::UnityType::Vector3 vec1(x1, y1, z1);
        UnityResolve::UnityType::Vector3 vec2(x2, y2, z2);
        return vec1.Dot(vec2);
    }
    
    float unity_resolve_vector3_distance(float x1, float y1, float z1, float x2, float y2, float z2) {
        UnityResolve::UnityType::Vector3 vec1(x1, y1, z1);
        UnityResolve::UnityType::Vector3 vec2(x2, y2, z2);
        return vec1.Distance(vec2);
    }
    
    // Quaternion operations
    void unity_resolve_quaternion_euler(float x, float y, float z, float* qx, float* qy, float* qz, float* qw) {
        if (!qx || !qy || !qz || !qw) return;
        UnityResolve::UnityType::Quaternion quat;
        quat.Euler(x, y, z);
        *qx = quat.x;
        *qy = quat.y;
        *qz = quat.z;
        *qw = quat.w;
    }
    
    void unity_resolve_quaternion_to_euler(float qx, float qy, float qz, float qw, float* x, float* y, float* z) {
        if (!x || !y || !z) return;
        UnityResolve::UnityType::Quaternion quat(qx, qy, qz, qw);
        auto euler = quat.ToEuler();
        *x = euler.x;
        *y = euler.y;
        *z = euler.z;
    }
    
    void unity_resolve_quaternion_look_rotation(float forward_x, float forward_y, float forward_z, float* qx, float* qy, float* qz, float* qw) {
        if (!qx || !qy || !qz || !qw) return;
        UnityResolve::UnityType::Vector3 forward(forward_x, forward_y, forward_z);
        auto quat = UnityResolve::UnityType::Quaternion::LookRotation(forward);
        *qx = quat.x;
        *qy = quat.y;
        *qz = quat.z;
        *qw = quat.w;
    }
    
    // Mesh operations
    void* unity_resolve_mesh_get_bounds(void* mesh, float* center_x, float* center_y, float* center_z, float* extents_x, float* extents_y, float* extents_z) {
        if (!mesh || !center_x || !center_y || !center_z || !extents_x || !extents_y || !extents_z) return nullptr;
        auto* m = static_cast<UnityResolve::UnityType::Mesh*>(mesh);
        auto bounds = m->GetBounds();
        *center_x = bounds.m_vCenter.x;
        *center_y = bounds.m_vCenter.y;
        *center_z = bounds.m_vCenter.z;
        *extents_x = bounds.m_vExtents.x;
        *extents_y = bounds.m_vExtents.y;
        *extents_z = bounds.m_vExtents.z;
        return mesh;
    }
    
    // Renderer operations  
    void* unity_resolve_renderer_get_bounds(void* renderer, float* center_x, float* center_y, float* center_z, float* extents_x, float* extents_y, float* extents_z) {
        if (!renderer || !center_x || !center_y || !center_z || !extents_x || !extents_y || !extents_z) return nullptr;
        auto* r = static_cast<UnityResolve::UnityType::Renderer*>(renderer);
        auto bounds = r->GetBounds();
        *center_x = bounds.m_vCenter.x;
        *center_y = bounds.m_vCenter.y;
        *center_z = bounds.m_vCenter.z;
        *extents_x = bounds.m_vExtents.x;
        *extents_y = bounds.m_vExtents.y;
        *extents_z = bounds.m_vExtents.z;
        return renderer;
    }
    
    // CapsuleCollider operations
    void unity_resolve_capsule_collider_get_center(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* cap = static_cast<UnityResolve::UnityType::CapsuleCollider*>(collider);
        auto center = cap->GetCenter();
        *x = center.x;
        *y = center.y;
        *z = center.z;
    }
    
    void unity_resolve_capsule_collider_get_direction(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* cap = static_cast<UnityResolve::UnityType::CapsuleCollider*>(collider);
        auto direction = cap->GetDirection();
        *x = direction.x;
        *y = direction.y;
        *z = direction.z;
    }
    
    float unity_resolve_capsule_collider_get_height(void* collider) {
        if (!collider) return 0.0f;
        auto* cap = static_cast<UnityResolve::UnityType::CapsuleCollider*>(collider);
        auto height_vec = cap->GetHeight(); // Returns Vector3 (seems to be an issue in the original header)
        // In Unity, height should be a float, but the original header returns Vector3
        // We'll assume the actual height value is in the x component
        return height_vec.x;
    }
    
    float unity_resolve_capsule_collider_get_radius(void* collider) {
        if (!collider) return 0.0f;
        auto* cap = static_cast<UnityResolve::UnityType::CapsuleCollider*>(collider);
        auto radius_vec = cap->GetRadius(); // Returns Vector3 (seems to be an issue in the original header)
        // In Unity, radius should be a float, but the original header returns Vector3
        // We'll assume the actual radius value is in the x component
        return radius_vec.x;
    }
    
    // BoxCollider operations
    void unity_resolve_box_collider_get_center(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* box = static_cast<UnityResolve::UnityType::BoxCollider*>(collider);
        auto center = box->GetCenter();
        *x = center.x;
        *y = center.y;
        *z = center.z;
    }
    
    void unity_resolve_box_collider_get_size(void* collider, float* x, float* y, float* z) {
        if (!collider || !x || !y || !z) return;
        auto* box = static_cast<UnityResolve::UnityType::BoxCollider*>(collider);
        auto size = box->GetSize();
        *x = size.x;
        *y = size.y;
        *z = size.z;
    }
    
    // Static field operations
    void unity_resolve_field_get_static_value_int(void* field, int* value) {
        if (!field || !value) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->GetStaticValue<int>(value);
    }
    
    void unity_resolve_field_set_static_value_int(void* field, int value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->SetStaticValue<int>(&value);
    }
    
    void unity_resolve_field_get_static_value_float(void* field, float* value) {
        if (!field || !value) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->GetStaticValue<float>(value);
    }
    
    void unity_resolve_field_set_static_value_float(void* field, float value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->SetStaticValue<float>(&value);
    }
    
    void unity_resolve_field_get_static_value_bool(void* field, bool* value) {
        if (!field || !value) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->GetStaticValue<bool>(value);
    }
    
    void unity_resolve_field_set_static_value_bool(void* field, bool value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->SetStaticValue<bool>(&value);
    }
    
    void unity_resolve_field_get_static_value_object(void* field, void** value) {
        if (!field || !value) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->GetStaticValue<void*>(value);
    }
    
    void unity_resolve_field_set_static_value_object(void* field, void* value) {
        if (!field) return;
        auto* field_ptr = static_cast<UnityResolve::Field*>(field);
        field_ptr->SetStaticValue<void*>(&value);
    }
    
    // Method argument information
    int unity_resolve_method_get_arg_count(void* method) {
        if (!method) return 0;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        return static_cast<int>(method_ptr->args.size());
    }
    
    void* unity_resolve_method_get_arg(void* method, int index) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        if (index < 0 || index >= static_cast<int>(method_ptr->args.size())) return nullptr;
        return method_ptr->args[index];
    }
    
    const char* unity_resolve_method_arg_get_name(void* arg) {
        if (!arg) return nullptr;
        auto* arg_ptr = static_cast<UnityResolve::Method::Arg*>(arg);
        return arg_ptr->name.c_str();
    }
    
    const char* unity_resolve_method_arg_get_type_name(void* arg) {
        if (!arg) return nullptr;
        auto* arg_ptr = static_cast<UnityResolve::Method::Arg*>(arg);
        return arg_ptr->pType->name.c_str();
    }
    
    // Assembly loading (Mono injection)
    void* unity_resolve_assembly_load(const char* path, const char* namespace_name, const char* class_name, const char* method_desc) {
        if (!path) return nullptr;
        std::string ns = namespace_name ? namespace_name : "";
        std::string cls = class_name ? class_name : "";
        std::string desc = method_desc ? method_desc : "";
        
        auto* assembly_load = new UnityResolve::AssemblyLoad(std::string(path), ns, cls, desc);
        return assembly_load;
    }
    
    // Runtime method invocation with multiple arguments
    void* unity_resolve_method_runtime_invoke(void* method, void* instance, void** args, int arg_count) {
        if (!method) return nullptr;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        
        // Access the static mode variable directly
        if (UnityResolve::mode_ == UnityResolve::Mode::Il2Cpp) {
            return UnityResolve::Invoke<void*>("il2cpp_runtime_invoke", 
                method_ptr->address, instance, arg_count > 0 ? args : nullptr, nullptr);
        } else {
            return UnityResolve::Invoke<void*>("mono_runtime_invoke", 
                method_ptr->address, instance, arg_count > 0 ? args : nullptr, nullptr);
        }
    }
    
    // Method compilation (for Mono)
    void unity_resolve_method_compile(void* method) {
        if (!method) return;
        auto* method_ptr = static_cast<UnityResolve::Method*>(method);
        method_ptr->Compile();
    }
    
    // Helper functions for argument preparation
    void* unity_resolve_box_value_int(int value) {
        if (UnityResolve::mode_ == UnityResolve::Mode::Il2Cpp) {
            // For Il2Cpp, we need to box primitive values properly
            auto* int_class = UnityResolve::Get("mscorlib.dll")->Get("Int32", "System");
            if (int_class) {
                auto* boxed = int_class->New<void*>();
                if (boxed) {
                    // Copy the value into the boxed object (after the object header)
                    *reinterpret_cast<int*>(reinterpret_cast<char*>(boxed) + sizeof(void*)) = value;
                    return boxed;
                }
            }
        }
        // For Mono or fallback, use static storage (not ideal but safer than new)
        static thread_local int temp_value;
        temp_value = value;
        return &temp_value;
    }
    
    void* unity_resolve_box_value_float(float value) {
        if (UnityResolve::mode_ == UnityResolve::Mode::Il2Cpp) {
            auto* float_class = UnityResolve::Get("mscorlib.dll")->Get("Single", "System");
            if (float_class) {
                auto* boxed = float_class->New<void*>();
                if (boxed) {
                    *reinterpret_cast<float*>(reinterpret_cast<char*>(boxed) + sizeof(void*)) = value;
                    return boxed;
                }
            }
        }
        static thread_local float temp_value;
        temp_value = value;
        return &temp_value;
    }
    
    void* unity_resolve_box_value_bool(bool value) {
        if (UnityResolve::mode_ == UnityResolve::Mode::Il2Cpp) {
            auto* bool_class = UnityResolve::Get("mscorlib.dll")->Get("Boolean", "System");
            if (bool_class) {
                auto* boxed = bool_class->New<void*>();
                if (boxed) {
                    *reinterpret_cast<bool*>(reinterpret_cast<char*>(boxed) + sizeof(void*)) = value;
                    return boxed;
                }
            }
        }
        static thread_local bool temp_value;
        temp_value = value;
        return &temp_value;
    }
    
    // Simplified runtime invoke for common cases
    void* unity_resolve_method_invoke_with_args(void* method, void* instance, int arg_count, ...) {
        if (!method) return nullptr;
        
        va_list args;
        va_start(args, arg_count);
        
        void** arg_array = nullptr;
        if (arg_count > 0) {
            arg_array = new void*[arg_count];
            for (int i = 0; i < arg_count; i++) {
                arg_array[i] = va_arg(args, void*);
            }
        }
        
        va_end(args);
        
        void* result = unity_resolve_method_runtime_invoke(method, instance, arg_array, arg_count);
        
        if (arg_array) {
            delete[] arg_array;
        }
        
        return result;
    }
    
    // Type operations
    const char* unity_resolve_type_get_name(void* type) {
        if (!type) return nullptr;
        auto* type_ptr = static_cast<UnityResolve::Type*>(type);
        return type_ptr->name.c_str();
    }
    
    int unity_resolve_type_get_size(void* type) {
        if (!type) return 0;
        auto* type_ptr = static_cast<UnityResolve::Type*>(type);
        return type_ptr->size;
    }
    
    void* unity_resolve_type_get_cs_type(void* type) {
        if (!type) return nullptr;
        auto* type_ptr = static_cast<UnityResolve::Type*>(type);
        return type_ptr->GetCSType();
    }
    
}