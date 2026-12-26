#version 450

layout(push_constant) uniform Paint {
    vec4 color;
    vec2 size;
    float depth;
};

layout(location = 0) out vec4 pixel;

void main() {
    pixel = color;
}
