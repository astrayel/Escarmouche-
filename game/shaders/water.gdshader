shader_type spatial;
render_mode depth_draw_opaque, cull_disabled, specular_schlick_ggx;
#include "common.gdshaderinc"
uniform sampler2D waves : filter_linear_mipmap, repeat_enable;
varying vec3 wpos;
void vertex() { wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec2 p = wpos.xz; float d = wpos.y - height_at(p); if (d < 0.0 || p.x < 0.0 || p.y < 0.0 || p.x > g_size.x || p.y > g_size.y) { discard; }
	vec4 a = texture(waves, p * 0.11 + vec2(0.013, 0.031) * TIME), b = texture(waves, p * 0.23 - vec2(0.021, -0.017) * TIME); vec2 n = (a.xy + b.xy - 1.0) * 0.6; NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3(n.x, 1.0, n.y)), 0.0)).xyz);
	float foam = smoothstep(0.28, 0.0, d + (a.a - 0.5) * 0.25) * smoothstep(0.35, 0.7, b.a) + smoothstep(0.80, 0.92, a.a * 0.55 + b.a * 0.5) * 0.35; vec3 c = mix(vec3(0.075, 0.125, 0.115), vec3(0.020, 0.052, 0.066), smoothstep(0.1, 1.6, d));
	ALBEDO = mix(c, vec3(0.62, 0.68, 0.66), clamp(foam, 0.0, 0.8)) * fog_at(wpos); float fog = fog_at(wpos); ROUGHNESS = mix(mix(0.6, 0.07, fog), 0.6, foam); SPECULAR = 0.6 * fog; ALPHA = clamp(smoothstep(0.0, 0.9, d) * 0.62 + 0.28 + foam, 0.0, 0.96);
}
