#version 330 core
in vec3 local, world, value;
flat in vec4 state; // glow, shade
flat in int kind, part;
out vec4 color;
uniform sampler3D tone;
uniform sampler2D reflection;
uniform vec2 pixels;
uniform vec3 camera;
uniform int linear;
uniform vec3 dark[8], bright[8], stretch[8];

vec3 shown(vec3 light) {
    vec3 at = clamp((log2(max(light, 1e-6)) + 10.) / 15.5, 0., 1.);
    return texture(tone, (at * 32. + .5) / 33.).rgb;
}

#ifdef LACQUER
in vec4 piano;
uniform vec4 lights[LIGHTS * 4]; // middle, two half axes, tint
uniform vec4 stops[LIGHTS * 4];  // eight pairs of place and level
uniform int count;
uniform vec4 lid[3]; // the hinge line and two edges of the open lid

float along(int i, float x) {
    vec2 before = stops[4 * i].xy;
    if (x <= before.x) return before.y;
    for (int k = 1; k < 8; k++) {
        vec4 pair = stops[4 * i + k / 2];
        vec2 next = (k & 1) == 0 ? pair.xy : pair.zw;
        if (x < next.x) return mix(before.y, next.y, smoothstep(before.x, next.x, x));
        before = next;
    }
    return before.y;
}

// What a ray of the camera finds in the studio.
vec3 studio(vec3 from, vec3 ray) {
    vec3 found = vec3(.0353, .0396, .0490);
    float nearest = 1e9;
    for (int i = 0; i < count; i++) {
        vec4 middle = lights[4 * i];
        vec3 u = lights[4 * i + 1].xyz, v = lights[4 * i + 2].xyz;
        vec3 n = cross(u, v);
        float face = dot(ray, n);
        if (middle.w == 0. && face > 0.) continue; // a lamp shines to one side
        float t = dot(middle.xyz - from, n) / face;
        if (!(t > 1e-3 && t < nearest)) continue;
        vec3 at = from + t * ray - middle.xyz;
        float x = dot(at, u) / dot(u, u), y = dot(at, v) / dot(v, v);
        if (abs(x) > 1. || abs(y) > 1.) continue;
        nearest = t;
        found = lights[4 * i + 3].rgb * along(i, x * .5 + .5);
    }
    // The lid is in the way of what lies behind it.
    vec3 u = lid[1].xyz, v = lid[2].xyz, n = cross(u, v);
    float t = dot(lid[0].xyz - from, n) / dot(ray, n);
    if (t > .02 && t < nearest) {
        vec3 at = from + t * ray - lid[0].xyz;
        float x = dot(at, u) / dot(u, u), y = dot(at, v) / dot(v, v);
        if (x > 0. && y > 0. && y < 1. && x < mix(1., .5, smoothstep(.35, .7, y))) found = vec3(.006, .004, .003);
    }
    return found;
}

vec3 surface() {
    vec3 n = normalize(value), ray = normalize(world - camera);
    if (dot(n, ray) > 0.) n = -n;
    float c = -dot(n, ray);
    float g = sqrt(1.25 + c * c);
    float a = (g - c) / (g + c), b = (c * (g + c) - 1.) / (c * (g - c) + 1.);
    float fresnel = .5 * a * a * (1. + b * b);
    float coat = kind == 0 ? .32 : kind == 1 ? .46 : .4;
    float mirror = 1. - (1. - coat * fresnel) * (1. - fresnel);
    // What the lid sees changes with its angle, and it is mostly the studio.
    bool moving = part == 1 || part == 2 || part == 7;
    float free_ = moving ? 1. : smoothstep(.2, .8, piano.a);
    vec3 seen = studio(world, reflect(ray, n)) * free_;
    vec3 own = moving ? vec3(.0006) : piano.rgb * piano.rgb * piano.rgb * 8.;
    if (kind == 1 && n.y < -.9) {
        vec4 keys = texture(reflection, gl_FragCoord.xy / pixels);
        seen = mix(seen, keys.rgb, keys.a);
        own = mix(own, vec3(0.), keys.a);
    } else if (kind == 0 && part == 1 && dot(n, normalize(cross(lid[1].xyz, lid[2].xyz))) < -.99) {
        // The underside of the lid sees the inside and the edge of the case.
        vec4 inside = texture(reflection, gl_FragCoord.xy / pixels);
        seen = mix(vec3(.004), inside.rgb, inside.a);
        own = vec3(0.);
    }
    return seen * mirror + own;
}
#else
float hash(ivec3 p) {
    uvec3 q = uvec3(p) * uvec3(1597334673u, 3812015801u, 2798796415u);
    uint n = (q.x ^ q.y ^ q.z) * 1597334673u;
    n = (n ^ (n >> 16)) * 2246822519u;
    return float(n >> 8) / 16777216.;
}
float noise(vec3 p) {
    ivec3 i = ivec3(floor(p));
    vec3 f = fract(p);
    f = f * f * (3. - 2. * f);
    vec4 a = vec4(hash(i), hash(i + ivec3(0, 1, 0)), hash(i + ivec3(0, 0, 1)), hash(i + ivec3(0, 1, 1)));
    vec4 b = vec4(hash(i + ivec3(1, 0, 0)), hash(i + ivec3(1, 1, 0)), hash(i + ivec3(1, 0, 1)), hash(i + ivec3(1)));
    vec4 c = mix(a, b, f.x);
    vec2 d = mix(c.xz, c.yw, f.y);
    return mix(d.x, d.y, f.z);
}

vec3 surface() {
    vec3 light = value * value * value * 8.;
    int g = kind - 3;
    if (g >= 0 && g < 8) {
        vec3 p = local;
        if (g == 1) p = vec3(mat2(.81412, .58070, -.58070, .81412) * p.xy, p.z);
        p *= stretch[g];
        float sum = .5, weight = .53, total = 0.;
        vec3 wide = fwidth(p);
        float blur = max(wide.x, max(wide.y, wide.z));
        for (int k = 0; k < 4; k++) {
            // Leave out what is finer than the pixels.
            sum += weight * (noise(p) - .5) * (1. - smoothstep(.35, 1.1, blur));
            p = p * 2. + 17.;
            blur *= 2.;
            weight *= .5;
        }
        light *= mix(dark[g], bright[g], clamp((sum - .25) / .49, 0., 1.));
    }
    return light * (1. - state.y);
}
#endif

void main() {
    vec3 light = surface();
    vec3 glow = vec3(1., .616, .180);
    if (part >= 400) {
        light = mix(light, vec3(5., 3.4, 1.5), state.x);
    }
    if (linear != 0) {
        color = vec4(mix(light, glow * vec3(1., .55, .12) * .9, part < 400 ? state.x * .6 : 0.), 1.);
        return;
    }
    vec3 out_ = shown(light);
    if (part < 400) out_ = mix(out_, glow, state.x);
    color = vec4(out_, 1.);
}
