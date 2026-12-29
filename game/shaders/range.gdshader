shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, blend_mix, shadows_disabled, fog_disabled;
#include "common.gdshaderinc"
varying vec4 col;
varying vec2 cfg;
void vertex() {
	col = COLOR;
	cfg = INSTANCE_CUSTOM.xy;
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float h = height_at(wp.xz);
	VERTEX.y = h - MODEL_MATRIX[3].y + 0.14;
}
void fragment() {
	float r = length(UV * 2.0 - 1.0);
	if (r > 1.0) discard;
	float w = max(fwidth(r), 0.0025);
	float dash = cfg.x > 0.5 ? smoothstep(0.30, 0.45, abs(fract((atan(UV.y - 0.5, UV.x - 0.5) / 6.2832 + TIME * 0.025) * 24.0) - 0.5) * 2.0) : 1.0;
	float outer = smoothstep(1.0, 1.0 - w * 1.6, r);
	float inner = smoothstep(1.0 - w * 4.5, 1.0 - w * 2.2, r);
	float ring = outer * inner * dash;
	float fill = cfg.y * smoothstep(1.0, 0.92, r);
	ALBEDO = col.rgb;
	ALPHA = clamp(ring * col.a + fill, 0.0, 0.9);
}
