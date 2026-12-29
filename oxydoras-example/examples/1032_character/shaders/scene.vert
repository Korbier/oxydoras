#version 450
#extension GL_GOOGLE_include_directive : require

#define JOINT_MATRICES_BINDING 4
#define VERTEX_JOINTS_BINDING 5
#include "skinning.glsl"

struct Object {
    mat4 world_from_object;
    uint material;
    Skin skin;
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
layout(location = 3) in vec4 tangent;

layout(location = 0) out vec3 world_position;
layout(location = 1) out vec3 world_normal;
// `flat` : le même numéro sur tout le triangle, sans mélange entre ses sommets.
layout(location = 2) flat out uint material;
layout(location = 3) out vec2 texture_position;
layout(location = 4) out vec4 world_tangent;

// Une boule aplatie a des normales plus verticales qu'une boule : la matrice de l'objet les pencherait du mauvais côté. Celle-ci convient à
// toutes les tailles. C'est la transposée de l'inverse, à un facteur près, sans calculer d'inverse.
vec3 to_world_normal(mat3 world_from_object, vec3 normal) {
    vec3 x = world_from_object[0], y = world_from_object[1], z = world_from_object[2];
    // Dans un miroir, ce facteur est négatif : il faut le corriger, sinon la normale entrerait dans l'objet.
    float mirror = dot(cross(x, y), z) < 0.0 ? -1.0 : 1.0;
    return mirror * (mat3(cross(y, z), cross(z, x), cross(x, y)) * normal);
}

void main() {
    // Vulkan compte à partir du `first_object` donné à `GpuMeshes::draw`.
    Object object = objects[gl_InstanceIndex];
    // Le squelette change la matrice d'un sommet à l'autre. Pour un objet rigide, c'est toujours celle de l'objet. La suite ne fait pas de différence.
    mat4 world_from_mesh = world_from_vertex(object.skin, object.world_from_object);
    vec4 world = world_from_mesh * vec4(position, 1.0);
    gl_Position = clip_from_world * world;
    world_position = world.xyz;
    // `lighting.glsl` lui rendra sa longueur de 1. On le fait ici aussi, car les sommets d'un même triangle doivent peser autant.
    world_normal = normalize(to_world_normal(mat3(world_from_mesh), normal));
    // La tangente est dans la surface : la matrice de l'objet la tourne et l'étire comme elle. `w` ne change que dans un miroir, où la droite et la
    // gauche s'échangent.
    float mirror = determinant(mat3(world_from_mesh)) < 0.0 ? -1.0 : 1.0;
    world_tangent = vec4(normalize(mat3(world_from_mesh) * tangent.xyz), tangent.w * mirror);
    material = object.material;
    texture_position = uv;
}
