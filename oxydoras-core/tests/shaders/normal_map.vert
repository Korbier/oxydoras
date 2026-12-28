#version 450

layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;
layout(location = 2) in vec2 uv;
layout(location = 3) in vec4 tangent;
layout(location = 4) in uint material;

layout(location = 0) out vec3 out_normal;
layout(location = 1) out vec4 out_tangent;
layout(location = 2) out vec2 texture_position;
layout(location = 3) flat out uint material_index;

void main() {
    gl_Position = vec4(position.xy, 0.0, 1.0);
    out_normal = normal;
    out_tangent = tangent;
    texture_position = uv;
    material_index = material;
}
