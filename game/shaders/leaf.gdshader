shader_type spatial;
render_mode cull_disabled, depth_prepass_alpha, diffuse_lambert_wrap, specular_disabled;
#include "common.gdshaderinc"
uniform sampler2D tex : source_color, filter_linear_mipmap;
uniform float sway = 0.06;
varying vec3 wpos;
varying flat vec4 inst;
varying float shade;
void vertex() {
	inst = COLOR; shade = CUSTOM1.r; vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; float t = TIME * 1.3 + w.x * 0.35 + w.z * 0.3;
	if (inst.a < 0.1) { VERTEX += vec3(sin(t) + 0.4 * sin(t * 2.7 + UV.x * 5.0), 0.3 * sin(t * 1.7 + UV.y * 6.0), cos(t * 0.8)) * sway * clamp(VERTEX.y / 6.0, 0.0, 1.3); }
	wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	vec4 t = texture(tex, UV); ALPHA = t.a; ALPHA_SCISSOR_THRESHOLD = 0.42;
	if (!FRONT_FACING) { NORMAL = -NORMAL; }
	NORMAL = normalize(mix(NORMAL, (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz, 0.25));
	vec3 lt = mix(t.rgb, vec3(dot(t.rgb, vec3(0.3333))), 0.45); vec3 c = inst.rgb * lt * 1.5 * (0.35 + 0.95 * shade); c = mix(c, vec3(0.20, 0.13, 0.06) * t.g, clamp(inst.a * 1.6, 0.0, 0.7));
	ALBEDO = c * fog_at(wpos); ROUGHNESS = 0.8; BACKLIGHT = c * 0.35;
}
