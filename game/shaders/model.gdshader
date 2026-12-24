// Modèles cuits : albédo + masque d'équipe, normale en espace objet + rugosité ; squelette optionnel lu en texture.
shader_type spatial;
render_mode cull_back, diffuse_burley, specular_schlick_ggx;
#include "common.gdshaderinc"
uniform sampler2D tex_a : source_color, filter_linear_mipmap_anisotropic, hint_default_white;
uniform sampler2D tex_n : filter_linear_mipmap;
uniform sampler2D bones : filter_nearest, repeat_disable;
uniform int nb = 0;
uniform bool baked = true;
uniform vec3 pivot = vec3(0.0);
uniform int spin_bone = -1;
uniform float metal = 0.0;
varying mat3 nm;
varying vec3 wpos;
varying vec4 vc;
varying flat vec4 inst;
mat4 row_mat(int b, float f) { int y = int(f + 0.5); vec4 a = texelFetch(bones, ivec2(b * 3, y), 0), c = texelFetch(bones, ivec2(b * 3 + 1, y), 0), d = texelFetch(bones, ivec2(b * 3 + 2, y), 0); return transpose(mat4(a, c, d, vec4(0.0, 0.0, 0.0, 1.0))); }
mat4 bone(int b, vec4 k) {
	mat4 m = row_mat(b, k.x) * (1.0 - k.z) + row_mat(b, k.y) * k.z;
	if (b == spin_bone) { float s = sin(k.w), c = cos(k.w), z = k.w > 50.0 ? 0.0 : 1.0; m = mat4(vec4(c * z, 0.0, -s * z, 0.0), vec4(0.0, z, 0.0, 0.0), vec4(s * z, 0.0, c * z, 0.0), vec4(pivot - vec3(c * pivot.x + s * pivot.z, pivot.y, c * pivot.z - s * pivot.x), 1.0)); }
	return m;
}
void vertex() {
	mat3 r = mat3(1.0); inst = COLOR; vc = CUSTOM1;
	if (nb > 0) { ivec2 b = ivec2(CUSTOM0.xy * 255.0 + 0.5); mat4 m = bone(b.x, INSTANCE_CUSTOM); if (CUSTOM0.z < 0.99) { m = m * CUSTOM0.z + bone(b.y, INSTANCE_CUSTOM) * (1.0 - CUSTOM0.z); } VERTEX = (m * vec4(VERTEX, 1.0)).xyz; r = mat3(m); NORMAL = normalize(r * NORMAL); }
	nm = mat3(MODELVIEW_MATRIX) * r; wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	vec4 a = vc; float rough = 0.85;
	if (baked) { a = texture(tex_a, UV); vec4 n = texture(tex_n, UV); NORMAL = normalize(nm * (n.xyz * 2.0 - 1.0)); rough = n.a; } else { a.rgb = pow(a.rgb, vec3(2.2)); }
	vec3 c = team_tint(a.rgb, inst.rgb, a.a);
	ALBEDO = burn(c, inst.a, wpos); float fog = fog_at(wpos); ALBEDO *= fog; ROUGHNESS = rough; METALLIC = metal * smoothstep(0.55, 0.3, rough); SPECULAR = 0.35 * fog;
}
