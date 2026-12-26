#version 330 core

flat in float shade;
out vec4 color;

void main() {
    color = vec4(vec3(shade), 1.0);
}
