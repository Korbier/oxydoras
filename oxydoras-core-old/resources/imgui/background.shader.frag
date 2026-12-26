#version 450

layout(location = 0) in vec2 outTextureCoords;
layout(location = 0) out vec4 outFragColor;

layout(set = 0, binding = 0) uniform sampler2D colorSampler;

void main() {
    outFragColor = texture(colorSampler, outTextureCoords);
}