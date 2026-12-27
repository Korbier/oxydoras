#version 450

layout(location = 0) in vec3 interpolated_color;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = vec4(interpolated_color, 1.0);
}
