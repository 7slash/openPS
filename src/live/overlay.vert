#version 330 core
in vec4 place; // clip space
in vec4 tint;  // premultiplied
in vec3 shape; // across, along, kind
out vec4 color;
out vec3 at;
void main() {
    gl_Position = place;
    color = tint;
    at = shape;
}
