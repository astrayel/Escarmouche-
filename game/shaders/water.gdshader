shader_type spatial;
render_mode depth_draw_opaque, cull_disabled, specular_schlick_ggx;
#include "common.gdshaderinc"
uniform sampler2D waves : filter_linear_mipmap, repeat_enable;
varying vec3 wpos;
void vertex() { wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec2 p = wpos.xz; float d = wpos.y - height_at(p); if (d < 0.0 || p.x < 0.0 || p.y < 0.0 || p.x > g_size.x || p.y > g_size.y) { discard; }
	vec4 a = texture(waves, p * 0.11 + vec2(0.013, 0.031) * TIME), b = texture(waves, p * 0.23 - vec2(0.021, -0.017) * TIME); vec2 n = (a.xy + b.xy - 1.0) * 0.6; NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3(n.x, 1.0, n.y)), 0.0)).xyz);
	// écume cantonnée à la rive et aux crêtes fines ; teinte de rivière, limoneuse au bord et sombre au fond
	float lap = d + (a.a - 0.5) * 0.30 + (b.b - 0.5) * 0.12; float foam = smoothstep(0.16, 0.02, lap) * smoothstep(0.42, 0.72, b.a) * 0.55 + smoothstep(0.80, 0.98, a.a * 0.5 + b.a * 0.55) * 0.10;
	vec3 c = mix(vec3(0.095, 0.105, 0.065), vec3(0.022, 0.043, 0.042), smoothstep(0.1, 1.5, d)); c *= 0.85 + 0.3 * texture(g_noise, p * 0.031).r;
	float fog = fog_at(wpos); ALBEDO = mix(c, vec3(0.50, 0.53, 0.48), foam) * fog; ROUGHNESS = mix(mix(0.6, 0.09, fog), 0.6, foam); SPECULAR = 0.55 * fog; ALPHA = clamp(smoothstep(0.0, 1.0, d) * 0.72 + 0.16 + foam, 0.0, 0.95);
}
