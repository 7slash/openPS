#version 330 core
in vec4 color;
in vec3 at;
out vec4 result;
void main() {
    float amount;
    if (at.z < .5) {
        // The shadow under a foot, soft towards its rim.
        float r = clamp(length(at.xy), 0., 1.);
        amount = 1. - r * r * (3. - 2. * r);
    } else {
        // The light around a string.
        float r = clamp(1. - abs(at.x), 0., 1.);
        amount = r * r;
    }
    result = color * amount;
}
