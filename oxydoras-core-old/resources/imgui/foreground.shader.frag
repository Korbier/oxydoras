#version 450
#extension GL_EXT_nonuniform_qualifier : enable

layout(push_constant) uniform PushConstants {
    vec2 scale;
    vec2 translate;
    uint texture_index;
} pc;

layout(set = 0, binding = 1) uniform sampler2D textures[];

layout(location = 0) in vec2 v_uv;
layout(location = 1) in vec4 v_color;

layout(location = 0) out vec4 out_color;

void main() {
    out_color = v_color * texture(textures[nonuniformEXT(pc.texture_index)], v_uv);
}
