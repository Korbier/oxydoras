#version 450

layout(location = 0) in vec2 position;

layout(push_constant) uniform Parameters {
    vec3 color;
};

layout(location = 0) out vec3 interpolated_color;

void main() {
    // Instance 0 à gauche, instance 1 à droite.
    gl_Position = vec4(position.x + float(gl_InstanceIndex) - 0.5, position.y, 0.0, 1.0);
    interpolated_color = color;
}
