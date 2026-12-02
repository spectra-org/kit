#version 440
// Tray icon recolour, per pixel on the GPU. Compiled to tint.frag.qsb
// by spectra-org/shell/tools/shaders/build.sh (the package rebuilds it). Visuals only; the
// numbers it needs come from TintIcon's analysis of the icon.
// Hue and saturation from `target`; lightness = centre + (luma - mean) * k,
// clamped (detail kept, colour replaced). No pixel comes out lighter than
// `maxL` (the text role's lightness), so icons never glow brighter than
// text. Straight-alpha maths on Qt's premultiplied texture; alpha kept.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float centre;
    float mean;
    float k;
    float maxL;
    vec4 target;
};

layout(binding = 1) uniform sampler2D source;

vec3 rgb2hsl(vec3 c) {
    float mx = max(c.r, max(c.g, c.b));
    float mn = min(c.r, min(c.g, c.b));
    float l = (mx + mn) * 0.5;
    float d = mx - mn;
    if (d < 1e-5)
        return vec3(0.0, 0.0, l);
    float s = l > 0.5 ? d / (2.0 - mx - mn) : d / (mx + mn);
    float h;
    if (mx == c.r)
        h = (c.g - c.b) / d + (c.g < c.b ? 6.0 : 0.0);
    else if (mx == c.g)
        h = (c.b - c.r) / d + 2.0;
    else
        h = (c.r - c.g) / d + 4.0;
    return vec3(h / 6.0, s, l);
}

float hue2rgb(float p, float q, float t) {
    t = fract(t);
    if (t < 1.0 / 6.0) return p + (q - p) * 6.0 * t;
    if (t < 0.5) return q;
    if (t < 2.0 / 3.0) return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    return p;
}

vec3 hsl2rgb(float h, float s, float l) {
    if (s < 1e-5)
        return vec3(l);
    float q = l < 0.5 ? l * (1.0 + s) : l + s - l * s;
    float p = 2.0 * l - q;
    return vec3(hue2rgb(p, q, h + 1.0 / 3.0), hue2rgb(p, q, h), hue2rgb(p, q, h - 1.0 / 3.0));
}

void main() {
    vec4 p = texture(source, qt_TexCoord0);
    if (p.a <= 0.0) {
        fragColor = vec4(0.0);
        return;
    }
    vec3 c = p.rgb / p.a;
    float y = dot(c, vec3(0.299, 0.587, 0.114));
    vec3 t = rgb2hsl(target.rgb);
    vec3 o = hsl2rgb(t.x, t.y, clamp(centre + (y - mean) * k, 0.0, maxL));
    fragColor = vec4(o * p.a, p.a) * qt_Opacity;
}
