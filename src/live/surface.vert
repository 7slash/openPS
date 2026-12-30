#version 330 core
in vec3 place;
in uint tag;
in vec4 stored; // the cube root of the light, or the normal and the free view
#ifdef LACQUER
in vec4 inside; // the cube root of the light from the piano itself
out vec4 piano;
#endif
uniform vec3 low, size;
uniform vec4 eye[3];
uniform float ratio;
uniform vec4 mirror; // a plane, or zero
uniform int only; // the lowest of a hundred parts in the mirror, or zero
uniform sampler2D parts;
out vec3 local, world, value;
flat out vec4 state;
flat out int kind, part;
void main() {
    part = int(tag & 511u);
    kind = int(tag >> 9u);
    local = low + place * size;
    vec4 p = vec4(local, 1.);
    vec4 a = texelFetch(parts, ivec2(0, part), 0);
    vec4 b = texelFetch(parts, ivec2(1, part), 0);
    vec4 c = texelFetch(parts, ivec2(2, part), 0);
    state = texelFetch(parts, ivec2(3, part), 0);
    world = vec3(dot(a, p), dot(b, p), dot(c, p));
#ifdef LACQUER
    piano = vec4(inside.rgb, stored.w);
    value = vec3(dot(a.xyz, stored.xyz), dot(b.xyz, stored.xyz), dot(c.xyz, stored.xyz));
#else
    value = stored.rgb;
#endif
    vec3 at = world;
    gl_ClipDistance[0] = 1.;
    if (mirror != vec4(0.)) {
        // Behind the plane, where its mirror image seems to be.
        float before = mirror.w - dot(mirror.xyz, at);
        at += 2. * before * mirror.xyz;
        bool seen = only > 0 ? part >= only && part < only + 100 : part < 1 || part > 2;
        gl_ClipDistance[0] = seen ? before : -1.;
    }
    vec3 q = vec3(dot(eye[0].xyz, at) + eye[0].w, dot(eye[1].xyz, at) + eye[1].w, dot(eye[2].xyz, at) + eye[2].w);
    const float near = .5, far = 16.;
    gl_Position = vec4(2. * q.x / 4160. - q.z, q.z - 2. * q.y / (4160. * ratio),
                       (q.z * (far + near) - 2. * far * near) / (far - near), q.z);
}
