#version 450

// Une seule fois par frame.
layout(set = 0, binding = 0) uniform Camera {
    mat4 clip_from_world;
};

// Pour chaque sommet du cube.
layout(location = 0) in vec3 position;
layout(location = 1) in vec3 normal;

// Pour chaque cube.
layout(location = 2) in vec3 cube_position;
layout(location = 3) in vec3 cube_color;

layout(location = 0) out vec3 interpolated_color;

void main() {
    gl_Position = clip_from_world * vec4(cube_position + position, 1.0);

    // Une lumière très simple, pour distinguer les faces : plus claires vers le haut, plus sombres vers le bas.
    float light = 0.6 + 0.4 * dot(normal, normalize(vec3(0.3, 0.8, 0.5)));
    interpolated_color = cube_color * light;
}
