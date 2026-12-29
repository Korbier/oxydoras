#version 450
#extension GL_GOOGLE_include_directive : require

#define JOINT_MATRICES_BINDING 2
#define VERTEX_JOINTS_BINDING 3
#include "skinning.glsl"

struct Object {
    mat4 world_from_object;
    uint material;
    Skin skin;
};

layout(std430, set = 0, binding = 1) readonly buffer Objects {
    Object objects[];
};

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;

layout(location = 0) out vec3 world_normal;
layout(location = 1) flat out uint material_index;

void main() {
    Object object = objects[gl_InstanceIndex];
    mat4 world_from_mesh = world_from_vertex(object.skin, object.world_from_object);
    // Une caméra très simple, tournée vers -Z : `x` et `y` de -1 à 1 remplissent l'image. Dans Vulkan, `y` descend.
    vec4 world = world_from_mesh * vec4(position, 1.0);
    gl_Position = vec4(world.x, -world.y, 0.5, 1.0);
    world_normal = mat3(world_from_mesh) * normal;
    material_index = object.material;
}
