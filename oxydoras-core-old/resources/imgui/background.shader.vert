#version 450

layout (location = 0) out vec2 outTextureCoords;

void main() {
    outTextureCoords = vec2((gl_VertexIndex == 2) ? 2.0 : 0.0, (gl_VertexIndex == 1) ? 2.0 : 0.0);
    gl_Position = vec4(outTextureCoords * 2.0 - 1.0, 0.0, 1.0);
}