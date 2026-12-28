#version 450

struct Object {
    mat4 world_from_object;
    uint material;
};

layout(set = 0, binding = 0) uniform Camera {
    mat4 clip_from_world;
};

// Tous les objets de la frame.
layout(std430, set = 0, binding = 1) readonly buffer Objects {
    Object objects[];
};

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 uv;

layout(location = 0) out float light;
// `flat` : le même numéro sur tout le triangle, sans mélange entre ses sommets.
layout(location = 1) flat out uint material;
layout(location = 2) out vec2 texture_position;

void main() {
    // Vulkan compte à partir du `first_object` donné à `GpuMeshes::draw`.
    Object object = objects[gl_InstanceIndex];
    gl_Position = clip_from_world * object.world_from_object * vec4(position, 1.0);

    // Suffit tant qu'un objet est agrandi autant dans toutes les directions. Sinon, il faudrait la transposée de l'inverse.
    vec3 world_normal = normalize(mat3(object.world_from_object) * normal);

    // Une lumière très simple, en attendant de vraies lampes dans le moteur.
    light = 0.6 + 0.4 * dot(world_normal, normalize(vec3(0.3, 0.8, 0.5)));
    material = object.material;
    texture_position = uv;
}
