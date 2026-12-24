// Particules triées, alpha prémultiplié : 0 fumée, 1 explosion animée, 2 halo, 3 traçante.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, blend_premul_alpha, shadows_disabled, fog_disabled;
#include "common.gdshaderinc"
uniform sampler2D smoke : source_color, filter_linear_mipmap;
uniform sampler2D boom : source_color, filter_linear_mipmap;
uniform sampler2D depth : hint_depth_texture, filter_nearest;
varying flat vec4 cus;
varying flat vec3 tint;
varying vec3 wpos;
void vertex() { cus = INSTANCE_CUSTOM; tint = COLOR.rgb; wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
vec2 cell(vec2 uv, float f, float n) { return (vec2(mod(f, n), floor(f / n)) + clamp(uv, 0.01, 0.99)) / n; }
void fragment() {
	int t = int(cus.x + 0.5); float d = textureLod(depth, SCREEN_UV, 0.0).r; vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, d, 1.0); float soft = clamp((VERTEX.z - v.z / v.w) / 0.55, 0.0, 1.0); vec3 c; float a;
	if (t == 0) { vec4 s = texture(smoke, cell(UV, cus.y, 4.0)); a = s.a * cus.z * soft; c = s.rgb * tint * 1.75 * a; }
	else if (t == 1) { float f = floor(cus.y); vec4 s = mix(texture(boom, cell(UV, f, 8.0)), texture(boom, cell(UV, min(f + 1.0, 63.0), 8.0)), fract(cus.y)); a = s.a * cus.z * soft; float hot = clamp((s.r - s.b) * 1.8, 0.0, 1.0); c = s.rgb * tint * mix(vec3(1.0), vec3(2.6, 1.7, 1.0), hot) * a; a *= mix(1.0, 0.75, hot); }
	else if (t == 2) { float r = length(UV * 2.0 - 1.0); a = 0.0; c = tint * pow(clamp(1.0 - r, 0.0, 1.0), 2.4) * cus.z * soft; }
	else { vec2 q = abs(UV * 2.0 - 1.0); a = 0.0; c = tint * (1.0 - q.x * q.x) * (1.0 - q.y) * cus.z; }
	float fv = fog_at(wpos); ALBEDO = c * fv; ALPHA = a;
}
