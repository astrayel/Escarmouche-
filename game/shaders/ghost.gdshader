// Aperçu d'un élément à poser : sa texture sous un voile de couleur, une maille sur quatre laissée à jour.
shader_type spatial;
render_mode cull_back, unshaded, shadows_disabled, fog_disabled;
uniform sampler2D tex_a : source_color, filter_linear_mipmap, hint_default_white;
instance uniform vec4 tint : source_color = vec4(1.0);
void fragment() {
	ivec2 p = ivec2(FRAGCOORD.xy); if ((p.x & 1) + (p.y & 1) == 0) { discard; }
	float l = dot(texture(tex_a, UV).rgb, vec3(0.30, 0.59, 0.11)); vec3 n = NORMAL * mat3(VIEW_MATRIX); // relief : une face par direction garde son ton
	ALBEDO = tint.rgb * (0.12 + 1.15 * sqrt(l)) * (0.55 + 0.25 * n.y + 0.18 * n.x);
}
