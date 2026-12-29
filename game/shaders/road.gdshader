// Ruban de route posé sur le terrain : goudron, pavés et macadam, trottoirs, bords effrités. Le terrain reste visible dessous (cratères, tranchées, eau).
shader_type spatial;
render_mode blend_mix, depth_draw_never, cull_disabled, diffuse_burley;
#include "common.gdshaderinc"
global uniform sampler2D g_ground : filter_nearest, repeat_disable;
uniform sampler2DArray layers : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray reliefs : filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 tint = vec4(0.0); // tracé en cours : couleur et force
varying vec3 wpos;
varying vec3 wn;
varying flat vec2 across;
varying float lift;
void vertex() {
	vec3 w = VERTEX; lift = w.y; w.y = height_at(w.xz) + lift; wpos = w; across = UV2;
	wn = normalize(vec3(height_at(w.xz - vec2(1.0, 0.0)) - height_at(w.xz + vec2(1.0, 0.0)), 2.0, height_at(w.xz - vec2(0.0, 1.0)) - height_at(w.xz + vec2(0.0, 1.0)))); NORMAL = wn;
	vec3 e = CAMERA_POSITION_WORLD - w; VERTEX = w + normalize(e) * (0.03 + 0.0008 * length(e)); // devant le sol, sans noyer les pieds
}
float rnd(vec2 p) { uvec2 q = uvec2(ivec2(p) + 65536) * uvec2(1597334677u, 3812015801u); uint n = (q.x ^ q.y) * 1597334677u; return float((n ^ (n >> 15u)) >> 8u) / 16777215.0; }
// Assise de pavés : u en travers, v en long. xy : bombé, z : teinte, w : joint. Les rangs sont décalés et chaque pierre a sa taille.
vec4 setts(vec2 p, vec2 size, float px) {
	p.y += (texture(g_noise, p * 0.06).r - 0.5) * 0.16; float r = floor(p.y / size.y); p.x += rnd(vec2(r, 7.0)) * size.x + (texture(g_noise, p * 0.05 + 0.3).g - 0.5) * 0.1; float i = floor(p.x / size.x); vec2 f = vec2(fract(p.x / size.x), fract(p.y / size.y));
	float a = (rnd(vec2(i, r)) - 0.5) * 0.28, b = (rnd(vec2(i + 1.0, r)) - 0.5) * 0.28; if (f.x < a) { i -= 1.0; b = a; a = (rnd(vec2(i, r)) - 0.5) * 0.28; f.x += 1.0; b += 1.0; } else if (f.x > 1.0 + b) { i += 1.0; a = b; b = (rnd(vec2(i + 1.0, r)) - 0.5) * 0.28; f.x -= 1.0; b += 1.0; } else { b += 1.0; }
	vec2 c = vec2((f.x - a) / (b - a), f.y) - 0.5; vec2 m = vec2(size.x * (b - a), size.y); vec2 d = (0.5 - abs(c)) * m; float g = min(d.x, d.y) + 0.004 * (rnd(vec2(i, r) + 31.0) - 0.5); float blur = clamp(px / size.y, 0.0, 1.0);
	return vec4(sign(c) * smoothstep(0.035, 0.0, d) * (1.0 - smoothstep(0.25, 0.8, blur)), rnd(vec2(i, r) + 13.0), mix(smoothstep(0.004 - px, 0.014 + px, g), 0.8, smoothstep(0.3, 0.9, blur)));
}
void layer(float l, vec2 p, float s, out vec4 a, out vec3 n) { vec3 u = vec3(p * s, l), v = vec3(mat2(vec2(0.52, 0.66), vec2(-0.66, 0.52)) * p * s * 1.13 + 0.37, l); float m = smoothstep(0.4, 0.6, texture(g_noise, p * 0.037 + 0.5).b); a = mix(texture(layers, u), texture(layers, v), m); n = mix(texture(reliefs, u).xyz, texture(reliefs, v).xyz, m); n.xy = n.xy * 2.0 - 1.0; }
void fragment() {
	float hw = COLOR.g * 8.0, u = UV.x, v = UV.y, au = abs(u); int k = int(COLOR.r * 2.0 + 0.5); int flags = int(COLOR.b * 15.0 + 0.5); bool kerb = (flags & 1) != 0; int mark = flags >> 1; vec2 p = wpos.xz; vec4 n = texture(g_noise, p * 0.021), n2 = texture(g_noise, p * 0.17), n3 = texture(g_noise, p * 0.71); float px = max(fwidth(u), fwidth(v)) * 0.5, far = length(VERTEX);
	// Seulement là où le sol porte encore la route : vérifié un peu vers l'axe, pour ne pas denteler le bord.
	int g = soil_of(textureLod(g_ground, (p - across * sign(u) * min(au, 0.9)) / g_size, 0.0).r); float a = float(g == 3 || g == 8 || g == 12 || g == 13 || tint.a > 0.0) * smoothstep(0.35, 0.65, COLOR.a * 1.3 - 0.15 + (n3.r - 0.5) * 0.5 * (1.0 - COLOR.a));
	vec3 col, r; vec4 t; float rough = 0.92, ao = 1.0; vec2 rel = vec2(0.0); // rel : pente dans le repère de la route
	float track = exp(-pow((au - min(0.85, hw * 0.4)) * 3.2, 2.0)); // passage des roues
	if (kerb && au > hw) {
		float e = au - hw; bool stone = e < 0.18; vec4 s = stone ? setts(vec2(v, 0.5), vec2(1.0, 1.0), px) : setts(vec2(v, e - 0.18), vec2(0.62, 0.45), px); layer(5.0, p, 0.13, t, r); r *= 0.25;
		col = (stone ? vec3(0.32, 0.305, 0.28) : vec3(0.24, 0.222, 0.198)) * (0.78 + 0.36 * s.z) * (0.75 + 0.5 * n2.g) * mix(0.5, 1.0, s.w) * mix(0.82, 1.1, n3.r); rel = vec2(s.y, s.x) * 0.28; ao = mix(0.6, 1.0, s.w);
		// Relief prononcé de la contremarche (0..0.05 m), chanfrein lumineux au sommet et ombre au pied du caniveau
		if (stone) {
			float riser = smoothstep(0.06, 0.0, e);
			float lip = exp(-pow((e - 0.048) * 55.0, 2.0));
			rel.x -= sign(u) * riser * 1.65;
			col *= mix(1.0, 0.72, smoothstep(0.04, 0.0, e));
			col += vec3(0.055, 0.05, 0.042) * lip * clamp(lift * 6.0, 0.0, 1.0);
			ao *= mix(0.55, 1.0, smoothstep(0.0, 0.045, e));
		}
	} else if (k == 0) {
		layer(3.0, p, 0.31, t, r); float grain = t.a; float patch_ = smoothstep(0.60, 0.63, texture(g_noise, vec2(u * 0.05 + v * 0.002, v * 0.031) + 0.7).r), old = smoothstep(0.3, 0.75, n.g);
		col = mix(vec3(0.060, 0.060, 0.062), vec3(0.104, 0.100, 0.095), old) * (0.72 + 0.56 * grain) * (0.86 + 0.28 * n3.r); col = mix(col, vec3(0.036, 0.036, 0.039) * (0.8 + 0.4 * grain), patch_ * 0.4);
		col = mix(col, col * 1.32 + 0.006, track * 0.55); col *= 1.0 - 0.22 * exp(-u * u * 5.0) * n2.r; r.xy *= 0.35 * (1.0 - track * 0.5); rough = mix(0.88, 0.66, track * 0.6 + patch_ * 0.3);
		float crack = abs(texture(g_noise, p * 0.09).r - texture(g_noise, p * 0.083 + 0.41).g); crack = smoothstep(0.012 + px * 0.05, 0.0, crack) * smoothstep(0.45, 0.7, n.r) * smoothstep(60.0, 20.0, far); col *= 1.0 - 0.6 * crack;
		col = mix(col, vec3(0.20, 0.165, 0.12) * (0.7 + 0.6 * t.a), smoothstep(hw - 0.75, hw + 0.1, au + (n2.a - 0.5) * 0.9) * (kerb ? 0.25 : 0.6)); // terre ramenée des bas-côtés
	} else if (k == 1) {
		vec4 s = setts(vec2(u, v), vec2(0.18, 0.135), px); layer(5.0, p, 0.13, t, r); r *= 0.2; float hue = fract(s.z * 7.3);
		col = mix(vec3(0.165, 0.160, 0.158), hue < 0.33 ? vec3(0.205, 0.165, 0.135) : vec3(0.150, 0.158, 0.170), 0.55) * (0.66 + 0.68 * s.z) * (0.74 + 0.52 * n.g) * mix(0.9, 1.12, n3.r); col = mix(vec3(0.075, 0.064, 0.050), col, s.w); col *= 1.0 + 0.16 * track; rel = s.xy * 0.42; ao = mix(0.55, 1.0, s.w); rough = mix(0.8, 0.58, track * 0.6 * s.w);
	} else {
		layer(3.0, p, 0.23, t, r); col = mix(t.rgb, vec3(dot(t.rgb, vec3(0.333))) * vec3(1.06, 1.0, 0.92), 0.55) * (0.80 + 0.34 * n.g); col *= 1.0 + 0.20 * track; col = mix(col, col * vec3(0.86, 0.92, 0.72), exp(-u * u * 6.0) * 0.5 * n2.g); r.xy *= 0.8 * (1.0 - track * 0.5);
	}
	if (kerb && au <= hw) { float w = smoothstep(0.55, 0.0, hw - au); col *= 1.0 - 0.44 * w; ao *= 1.0 - 0.25 * smoothstep(0.25, 0.0, hw - au); } // caniveau et ombre du trottoir
	// Signalisation horizontale : 1 axe discontinu, 2 axe continu, 3 axe+rives, 4 passages+axe, 5 passages cloutés
	if (mark > 0 && au <= hw) {
		float aa = max(px * 1.1, 0.015);
		float dash = smoothstep(0.08 + aa, 0.08 - aa, au) * smoothstep(2.6 + aa, 2.6 - aa, mod(v, 5.5));
		float solid = smoothstep(0.085 + aa, 0.085 - aa, au);
		float rive = float(hw > 1.8) * smoothstep(0.075 + aa, 0.075 - aa, abs(au - (hw - 0.24)));
		float period = mark == 5 ? 22.0 : 28.0;
		float cv = mod(v - 1.5, period);
		float in_cross = smoothstep(0.0, aa, cv) * smoothstep(2.4 + aa, 2.4 - aa, cv) * smoothstep(hw - 0.28, hw - 0.42, au);
		float zebra = in_cross * smoothstep(0.54 + aa, 0.54 - aa, fract(u * 1.15 + 0.25));
		float pm = 0.0;
		if (mark == 1) { pm = dash; }
		else if (mark == 2) { pm = solid; }
		else if (mark == 3) { pm = max(dash, rive); }
		else if (mark == 4) { pm = max(zebra, dash * (1.0 - in_cross)); }
		else if (mark == 5) {
			// Clous métalliques de passage piéton d'époque + bandes pâlies
			float studs = in_cross * smoothstep(0.14, 0.05, length(vec2(fract(u * 2.2) - 0.5, fract(cv * 0.42) - 0.5)));
			pm = max(zebra * 0.55, studs);
		}
		float wear = clamp(0.68 + 0.32 * n2.r - track * 0.22 - (1.0 - n3.g) * 0.14, 0.25, 0.92);
		vec3 pcol = mark == 5 ? vec3(0.70, 0.69, 0.65) : vec3(0.76, 0.72, 0.63);
		col = mix(col, pcol, pm * wear);
		rough = mix(rough, 0.62, pm * wear * 0.5);
	}
	float edge = kerb ? 1.0 - smoothstep(1.36, 1.56, au - hw) : 1.0 - smoothstep(-0.10, 0.12 + px, au - hw + (n3.g - 0.5) * 0.55 + (n2.b - 0.5) * 0.5 - 0.08 + (t.a - 0.5) * 0.12);
	vec4 m = texture(g_marks, p / g_size); a *= edge * (1.0 - smoothstep(0.30, 0.62, m.g + (n3.b - 0.5) * 0.25)); // chaussée arrachée par les obus
	col = mix(col, col * vec3(0.62, 0.55, 0.46), clamp(m.r * 0.5 + m.b * 0.3, 0.0, 0.6)); col *= 1.0 - 0.75 * smoothstep(0.05, 0.45, m.g);
	vec3 nn = normalize(wn + vec3(r.x + across.x * rel.x - across.y * rel.y, 0.0, r.y + across.y * rel.x + across.x * rel.y) * 0.9); NORMAL = normalize((VIEW_MATRIX * vec4(nn, 0.0)).xyz);
	float fog = fog_at(wpos); ALBEDO = mix(col, tint.rgb, tint.a) * fog; ROUGHNESS = rough; SPECULAR = 0.32 * fog; AO = ao; AO_LIGHT_AFFECT = 0.4; ALPHA = clamp(a, 0.0, 1.0);
}
