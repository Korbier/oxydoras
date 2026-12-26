#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Le rouge devient bleu, et le bleu rouge.
    pixel = texture(source, place).bgra;
}
