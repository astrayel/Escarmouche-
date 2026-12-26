shader_type spatial;
render_mode cull_disabled, diffuse_lambert_wrap, specular_disabled;
#include "common.gdshaderinc"
global uniform sampler2D g_ground : filter_nearest, repeat_disable;
varying vec3 wpos;
varying vec3 tint;
varying float shade;
uniform float reach = 90.0; // hauteur réduite avec la distance : aucune coupure visible
void vertex() {
	vec3 o = (MODEL_MATRIX * vec4(0.0, 0.0, 0.0, 1.0)).xyz; vec2 p = o.xz; int g = int(textureLod(g_ground, p / g_size, 0.0).r * 12.75 + 0.5); vec4 k = textureLod(g_marks, p / g_size, 0.0);
	float h = height_at(p); vec4 n = textureLod(g_noise, p * 0.021, 0.0); float keep = g == 0 ? 1.0 : (g == 1 ? 0.85 : (g == 7 ? 0.55 : (g == 2 ? 0.16 : (g == 10 ? 0.9 : (g == 11 ? 0.12 : (g == 9 ? 0.03 : 0.0))))));
	if (p.x < 0.3 || p.y < 0.3 || p.x > g_size.x - 0.3 || p.y > g_size.y - 0.3 || k.r + k.g * 2.0 + k.b * 0.8 > 0.4 || h < -1.0) { keep = 0.0; } keep *= smoothstep(reach, reach * 0.55, distance(CAMERA_POSITION_WORLD, vec3(p.x, h, p.y))); bool bank = g == 10 || h < -0.45 && h > -1.0;
	float z = step(COLOR.a, keep) * (bank ? 1.5 : 1.0) * (0.55 + 0.9 * n.g); VERTEX *= z; vec3 w = mat3(MODEL_MATRIX) * VERTEX; float t = TIME * 1.6 + p.x * 0.5 + p.y * 0.35; w += vec3(sin(t), 0.0, cos(t * 0.7)) * 0.09 * w.y * (0.5 + n.b);
	wpos = vec3(p.x + w.x, h + w.y - 0.02, p.y + w.z); VERTEX = (inverse(MODEL_MATRIX) * vec4(wpos, 1.0)).xyz; NORMAL = normalize(inverse(mat3(MODEL_MATRIX)) * vec3(0.0, 1.0, 0.0));
	vec3 a = mix(vec3(0.125, 0.165, 0.045), vec3(0.235, 0.245, 0.085), n.r), b = vec3(0.33, 0.27, 0.13); tint = (g == 1 || g == 7) ? mix(b, a, n.g * 0.4) : mix(a, b, bank ? 0.45 : n.a * 0.25); shade = CUSTOM1.r;
}
void fragment() { ALBEDO = tint * (0.40 + 0.85 * shade * shade) * fog_at(wpos); ROUGHNESS = 0.9; BACKLIGHT = ALBEDO * 0.3; if (!FRONT_FACING) { NORMAL = -NORMAL; } }
