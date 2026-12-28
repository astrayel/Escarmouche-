// Modèles cuits : albédo + masque d'équipe, normale en espace objet + rugosité ; squelette optionnel lu en texture.
shader_type spatial;
render_mode cull_back, diffuse_burley, specular_schlick_ggx;
#include "common.gdshaderinc"
uniform sampler2D tex_a : source_color, filter_linear_mipmap_anisotropic, hint_default_white;
uniform sampler2D tex_n : filter_linear_mipmap;
uniform sampler2D bones : filter_nearest, repeat_disable;
uniform int nb = 0;
uniform vec3 pivot = vec3(0.0);
uniform int spin_bone = -1;
uniform float metal = 0.0;
// Décor : usure à grande échelle et teinte par élément (tuile, pierre, planche), calculées et non cuites, donc jamais répétées.
uniform float wear = 0.0;
uniform float moss = 0.0;
uniform vec4 cell = vec4(0.0); // largeur, hauteur, décalage d'un rang sur deux, force
uniform vec4 slope = vec4(1.0, 0.0, 0.0, 9.0); // ordonnée du motif = y * x + z * y + z ; demi-épaisseur du parement concerné
uniform float around = -1.0; // ouvrage massif : rayon de la paroi ronde, 0 pour des faces planes ; ses assises suivent INSTANCE_CUSTOM.x (rang dans COURSES)
const vec4 COURSES[5] = { vec4(0.0), vec4(0.25, 0.12, 0.5, 0.42), vec4(0.5, 0.28, 0.5, 0.34), vec4(0.26, 40.0, 0.0, 0.32), vec4(1.1, 1.15, 0.5, 0.16) }; // aucune, brique, pierre, planches, tôle
varying vec3 at; // abscisse et ordonnée du motif, profondeur
varying flat vec2 lot; // graine, ton du bâtiment
varying mat3 nm;
varying vec3 wpos;
varying flat vec4 inst;
mat4 row_mat(int b, float f) { int y = int(f + 0.5); vec4 a = texelFetch(bones, ivec2(b * 3, y), 0), c = texelFetch(bones, ivec2(b * 3 + 1, y), 0), d = texelFetch(bones, ivec2(b * 3 + 2, y), 0); return transpose(mat4(a, c, d, vec4(0.0, 0.0, 0.0, 1.0))); }
mat4 bone(int b, vec4 k) {
	mat4 m = row_mat(b, k.x) * (1.0 - k.z) + row_mat(b, k.y) * k.z;
	if (k.w < -50.0) { if (b != spin_bone) return mat4(vec4(0.0), vec4(0.0), vec4(0.0), vec4(pivot, 1.0)); k.w += 100.0; } // tourelle seule
	if (b == spin_bone) { float s = sin(k.w), c = cos(k.w), z = k.w > 50.0 ? 0.0 : 1.0; m = mat4(vec4(c * z, 0.0, -s * z, 0.0), vec4(0.0, z, 0.0, 0.0), vec4(s * z, 0.0, c * z, 0.0), vec4(pivot - vec3(c * pivot.x + s * pivot.z, pivot.y, c * pivot.z - s * pivot.x), 1.0)); }
	return m;
}
void vertex() {
	mat3 r = mat3(1.0); inst = COLOR; at = vec3(VERTEX.x + INSTANCE_CUSTOM.x, dot(VERTEX.yz, slope.xy) + slope.z + INSTANCE_CUSTOM.y, VERTEX.z); lot = INSTANCE_CUSTOM.zw; if (around >= 0.0) { at = VERTEX; lot.x = INSTANCE_CUSTOM.x; }
	if (IN_SHADOW_PASS) { VERTEX -= NORMAL * (wear > 0.0 ? 0.045 : 0.035); } // le modèle simplifié qui porte l'ombre reste sous la surface fine : pas de damier d'auto-ombrage
	if (nb > 0) { ivec2 b = ivec2(CUSTOM0.xy * 255.0 + 0.5); mat4 m = bone(b.x, INSTANCE_CUSTOM); if (CUSTOM0.z < 0.99) { m = m * CUSTOM0.z + bone(b.y, INSTANCE_CUSTOM) * (1.0 - CUSTOM0.z); } VERTEX = (m * vec4(VERTEX, 1.0)).xyz; r = mat3(m); NORMAL = normalize(r * NORMAL); }
	nm = mat3(MODELVIEW_MATRIX) * r; wpos = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
vec3 hash3(ivec3 p) { uvec3 q = uvec3(p + 32768) * uvec3(1597334677u, 3812015801u, 2798796415u); uint n = (q.x ^ q.y ^ q.z) * 1597334677u; n ^= n >> 15u; return vec3((uvec3(n) * uvec3(1u, 2654435769u, 3242174889u)) >> 16u) / 65535.0; }
vec3 weather(vec3 c, float up, float dyed) {
	vec2 p = vec2(wpos.x + wpos.z * 0.83, wpos.y + (wpos.x - wpos.z) * 0.37); vec4 n = texture(g_noise, p * 0.043 + lot.x * 0.137), f = texture(g_noise, p * 0.19 + 0.3);
	c *= 1.0 + wear * ((n.r - 0.5) * 0.75 + (f.g - 0.5) * 0.3); c *= mix(vec3(1.0), mix(vec3(0.80, 0.88, 0.96), vec3(1.13, 1.06, 0.96), lot.y), wear);
	vec4 g = texture(g_noise, p * 1.9); c *= 1.0 + wear * ((g.b - 0.5) * 0.42 + (g.a - 0.5) * 0.22); // grain de matière, effacé de loin par les mipmaps
	float l = dot(c, vec3(0.30, 0.59, 0.11)); c = mix(vec3(l), c, 1.0 - 0.36 * (1.0 - dyed) * smoothstep(0.35, 0.95, (max(c.r, max(c.g, c.b)) - min(c.r, min(c.g, c.b))) / max(max(c.r, max(c.g, c.b)), 0.001))); // teintes vives rabattues vers des pigments naturels
	vec4 tile = cell; vec2 q = at.xy; if (around >= 0.0) { tile = COURSES[int(lot.x)]; tile.w *= dyed * smoothstep(0.75, 0.55, abs(up)); q.x = around > 0.0 ? atan(at.x, at.z) * around : at.x + at.z; }
	if (tile.w > 0.0) {
		q /= tile.xy; vec2 w = min(fwidth(q), vec2(fwidth(at.x) + fwidth(at.z), fwidth(at.y)) * 1.5 / tile.xy); /* sans la couture de atan */ float row = floor(q.y); float k = tile.w * smoothstep(0.9, 0.35, max(w.x, w.y)) * (around >= 0.0 ? 1.0 : step(abs(at.z + 0.02), slope.w)); vec3 h = hash3(ivec3(int(floor(q.x + tile.z * mod(row, 2.0))), int(row), int(lot.x)));
		c *= 1.0 + k * ((h.x - 0.5) * 1.3 + (h.z > 0.93 ? 0.45 : 0.0)); c = mix(c, c * vec3(0.86, 1.0, 1.16), (h.y - 0.5) * 2.0 * k);
		if (slope.w < 1.0 || around >= 0.0) { vec2 e = 0.5 - abs(fract(q + vec2(tile.z * mod(row, 2.0), 0.0)) - 0.5); e *= tile.xy; float t = min(e.x, e.y), o = fwidth(at.y); c = mix(c, tile.y < 0.2 ? vec3(0.34, 0.31, 0.27) : c * 0.45, (tile.y < 0.2 ? 0.7 : 0.82) * step(0.01, k) * smoothstep(0.007 + o, 0.003, t) * smoothstep(0.03, 0.008, o)); } // joint net de près, mortier clair entre les briques
	}
	return mix(c, vec3(0.085, 0.095, 0.035) * (0.6 + 0.8 * f.b), moss * smoothstep(0.56, 0.80, n.b * 0.75 + f.a * 0.25) * clamp(up * 1.5, 0.0, 1.0));
}
void fragment() {
	vec4 a = texture(tex_a, UV); vec4 n = texture(tex_n, UV); NORMAL = normalize(nm * (n.xyz * 2.0 - 1.0)); float rough = n.a;
	vec3 c = team_tint(a.rgb, inst.rgb, a.a); if (wear > 0.0) { c = weather(c, dot(NORMAL, (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz), a.a); }
	ALBEDO = burn(c, inst.a, wpos); float fog = fog_at(wpos); ALBEDO *= fog; ROUGHNESS = rough; METALLIC = metal * smoothstep(0.55, 0.3, rough); SPECULAR = 0.35 * fog;
}
