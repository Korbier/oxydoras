#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Du gris teinté en brun, plus sombre vers les coins.
    float grey = dot(texture(source, place).rgb, vec3(0.2, 0.7, 0.1));
    float corner = smoothstep(0.4, 0.8, distance(place, vec2(0.5)));
    pixel = vec4(vec3(1.3, 1.0, 0.7) * grey * (1.0 - 0.8 * corner), 1.0);
}
