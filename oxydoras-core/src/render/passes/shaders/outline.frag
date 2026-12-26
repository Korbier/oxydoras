#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

float brightness(vec2 offset) {
    return dot(texture(source, place + offset).rgb, vec3(0.2, 0.7, 0.1));
}

void main() {
    // Là où la lumière change d'un coup entre deux pixels voisins, il y a un bord : il devient noir.
    vec2 step = 1.0 / vec2(textureSize(source, 0));
    float across = brightness(vec2(step.x, 0.0)) - brightness(vec2(-step.x, 0.0));
    float down = brightness(vec2(0.0, step.y)) - brightness(vec2(0.0, -step.y));
    float edge = smoothstep(0.03, 0.1, length(vec2(across, down)));
    pixel = vec4(texture(source, place).rgb * (1.0 - edge), 1.0);
}
