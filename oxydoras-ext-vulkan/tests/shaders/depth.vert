#version 450

layout(location = 0) in vec2 position;

layout(push_constant) uniform Parameters {
    vec3 color;
    float depth; // de 0, tout près, à 1, au loin
};

layout(location = 0) out vec3 interpolated_color;

void main() {
    gl_Position = vec4(position, depth, 1.0);
    interpolated_color = color;
}
