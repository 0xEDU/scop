#version 330 core

layout (location = 0) in vec3 position;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;

flat out float shade;

void main() {
    gl_Position = projection * view * model * vec4(position, 1.0);
    // DrawArrays emits consecutive triples. Step through 13 shades in jumps of 5.
    int triangle = gl_VertexID / 3;
    int level = (triangle % 13) * 5 % 13;
    shade = mix(0.35, 0.85, float(level) / 12.0);
}
