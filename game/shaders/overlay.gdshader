// Anneaux de sélection (kind 0, pointillés en présélection) et barres de vie (kind 1).
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, blend_mix, shadows_disabled, fog_disabled, depth_test_disabled;
uniform int kind = 0;
varying flat vec4 col;
varying flat float hp;
void vertex() { col = COLOR; hp = INSTANCE_CUSTOM.x; }
void fragment() {
	if (kind == 0) { float r = length(UV * 2.0 - 1.0); float w = fwidth(r); float dash = hp > 0.5 ? smoothstep(0.35, 0.45, abs(fract((atan(UV.y - 0.5, UV.x - 0.5) / 6.2832 + TIME * 0.06) * 10.0) - 0.5) * 2.0) : 1.0; ALBEDO = col.rgb * col.rgb * 0.75; ALPHA = dash * col.a * smoothstep(1.0, 1.0 - w * 1.5, r) * smoothstep(0.86 - w, 0.90, r) * 0.9; }
	else { vec2 b = fwidth(UV) * 0.8; bool edge = UV.x < b.x || UV.x > 1.0 - b.x || b.y < 0.16 && (UV.y < b.y || UV.y > 1.0 - b.y); vec3 c = mix(vec3(0.95, 0.25, 0.12), col.rgb * col.rgb, smoothstep(0.25, 0.65, hp)); ALBEDO = edge ? vec3(0.0) : (UV.x < hp ? c : vec3(0.09, 0.07, 0.06)); ALPHA = edge ? 0.75 : 0.9; }
}
