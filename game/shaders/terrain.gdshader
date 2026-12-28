// Sols mélangés par hauteur, relief précalculé, parallaxe de près, roche projetée sur les pentes.
shader_type spatial;
render_mode diffuse_burley;
#include "common.gdshaderinc"
global uniform sampler2D g_ground : filter_nearest, repeat_disable;
uniform sampler2DArray layers : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2DArray reliefs : filter_linear_mipmap_anisotropic, repeat_enable;
uniform float grid = 0.0;
uniform vec4 zone = vec4(0.0); // zone de déploiement : x, z, rayon maximal
uniform float edge[64]; // étendue par cap
varying vec3 wpos;
varying vec3 wn;
// herbe, sec, boue, route, gué, fond, roche, champ, pavé, sable, marais, sentier, goudron, pavés de rue -> couche (la surface d'une route est peinte par road.gdshader) ; échelle par couche
const int LAYER[14] = int[](0, 1, 2, 3, 2, 2, 6, 4, 5, 7, 8, 9, 3, 5);
const float SCALE[10] = float[](0.17, 0.17, 0.16, 0.17, 0.1, 0.15, 0.11, 0.12, 0.13, 0.17);
const mat2 TURN = mat2(vec2(0.52, 0.66), vec2(-0.66, 0.52));
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.xz = clamp(w.xz, vec2(0.0), g_size); VERTEX.y = height_at(w.xz); wpos = vec3(w.x, VERTEX.y, w.z);
	wn = normalize(vec3(height_at(w.xz - vec2(1.0, 0.0)) - height_at(w.xz + vec2(1.0, 0.0)), 2.0, height_at(w.xz - vec2(0.0, 1.0)) - height_at(w.xz + vec2(0.0, 1.0)))); NORMAL = wn;
}
// Deux poses de la même texture, l'une tournée, réparties par le bruit : pas de motif répété.
void soil(int l, vec2 p, mat2 g, float m, out vec4 a, out vec3 n) {
	float s = SCALE[l]; bool one = l == 4 || l == 5; a = vec4(0.0); n = vec3(0.0);
	if (one || m < 0.99) { vec3 u = vec3(p * s, float(l)); float w = one ? 1.0 : 1.0 - m; a += textureGrad(layers, u, g[0] * s, g[1] * s) * w; n += (textureGrad(reliefs, u, g[0] * s, g[1] * s).xyz * vec3(2.0, 2.0, 1.0) - vec3(1.0, 1.0, 0.0)) * w; }
	if (!one && m > 0.01) { vec3 u = vec3(TURN * p * s + 0.37, float(l)); mat2 q = TURN * g * s; a += textureGrad(layers, u, q[0], q[1]) * m; vec3 r = textureGrad(reliefs, u, q[0], q[1]).xyz; n += vec3((transpose(TURN) * (r.xy * 2.0 - 1.0)) * 1.19, r.z) * m; }
}
void fragment() {
	vec2 p = wpos.xz; float far = length(VERTEX); vec4 n = texture(g_noise, p * 0.021), n2 = texture(g_noise, p * 0.17); mat2 g = mat2(dFdx(p), dFdy(p)); float m = smoothstep(0.40, 0.60, texture(g_noise, p * 0.037 + 0.5).b + (n2.g - 0.5) * 0.3);
	vec2 q = p + (n2.rg - 0.5) * 1.7 + (texture(g_noise, p * 0.71).ba - 0.5) * 0.5 - 0.5; vec2 f = fract(q); ivec2 c = ivec2(floor(q)); ivec2 hi = ivec2(g_size) - 1; int t[4]; float w[4]; int top = 0;
	for (int k = 0; k < 4; k++) { ivec2 d = ivec2(k & 1, k >> 1); t[k] = soil_of(texelFetch(g_ground, clamp(c + d, ivec2(0), hi), 0).r); w[k] = (d.x == 1 ? f.x : 1.0 - f.x) * (d.y == 1 ? f.y : 1.0 - f.y); for (int j = 0; j < k; j++) { if (t[j] == t[k] && w[k] > 0.0) { w[j] += w[k]; w[k] = 0.0; } } }
	for (int k = 1; k < 4; k++) { if (w[k] > w[top]) { top = k; } }
	if (far < 55.0) { vec3 v = normalize(CAMERA_POSITION_WORLD - wpos); int l = LAYER[t[top]]; float z = m > 0.5 && l != 4 && l != 5 ? textureLod(layers, vec3(TURN * p * SCALE[l] + 0.37, float(l)), 1.0).a : textureLod(layers, vec3(p * SCALE[l], float(l)), 1.0).a; p -= v.xz / max(v.y, 0.45) * (1.0 - z) * 0.055 * smoothstep(55.0, 25.0, far); }
	vec3 col = vec3(0.0), r = vec3(0.0); float h = 0.0, tot = 0.0, damp = 0.0;
	for (int k = 0; k < 4; k++) { if (w[k] < 0.012) { continue; } int u = t[k]; vec4 a; vec3 b; soil(LAYER[u], p, g, m, a, b); float x = w[k] * pow(w[k] + a.a * 0.6, 4.0); if (u == 4 || u == 5) { a.rgb *= 0.55; } else if (u < 2) { a.rgb *= mix(vec3(0.74, 0.87, 0.66), vec3(1.20, 1.10, 0.92), n.r); } else if (u != 8) { a.rgb *= 0.86 + 0.28 * n.g; } if (u == 10) { damp += x * smoothstep(0.42, 0.2, a.a); } col += a.rgb * x; r += b * x; h += a.a * x; tot += x; }
	bool top_rock = t[top] == 6; col /= tot; r /= tot; h /= tot; damp /= tot;
	float slope = smoothstep(top_rock ? 0.76 : 0.84, top_rock ? 0.58 : 0.68, wn.y + (n2.b - 0.5) * 0.16); vec4 k = texture(g_marks, wpos.xz / g_size); vec3 mud = textureGrad(layers, vec3(p * 0.16, 2.0), g[0] * 0.16, g[1] * 0.16).rgb;
	// talus projetés sur le plan le plus proche parmi huit azimuts et quatre inclinaisons : étirement borné, coutures brouillées par le bruit
	float az = round((atan(wn.z, wn.x) + (n2.g - 0.5) * 0.5) / TAU * 8.0) * TAU / 8.0, tilt = clamp(round(acos(clamp(wn.y, 0.0, 1.0)) / TAU * 16.0 + (n2.r - 0.5) * 0.6), 1.0, 4.0) * TAU / 16.0;
	mat3 plane = mat3(vec3(-sin(az), 0.0, cos(az)), vec3(-cos(tilt) * cos(az), sin(tilt), -cos(tilt) * sin(az)), vec3(0.0)); vec2 s = (wpos * plane).xy; mat2 gs = mat2((dFdx(wpos) * plane).xy, (dFdy(wpos) * plane).xy);
	if (slope > 0.01) { bool cliff = wpos.y + n2.r * 3.0 > 4.0; float side = cliff ? 1.0 : 0.0; vec4 a; vec3 b; if (!cliff) { soil(2, s, gs, m, a, b); a.rgb *= 0.8 + 0.4 * n2.b; } else { soil(6, s, gs, smoothstep(0.40, 0.60, texture(g_noise, s * 0.037 + 0.2).r + (texture(g_noise, s * 0.17).g - 0.5) * 0.3), a, b); a.rgb *= 0.72 + 0.56 * texture(g_noise, s * 0.013).b; } float x = clamp(slope * (0.9 + a.a), 0.0, 1.0); col = mix(col, a.rgb, x); r = mix(r, vec3(0.0, 0.0, 0.35 + 0.65 * a.a), x * side); }
	float soil_ = clamp(k.g * 1.9 + (n2.a - 0.5) * 0.6 * step(0.03, k.g), 0.0, 1.0); col = mix(col, mud * mix(vec3(0.95), vec3(0.17, 0.15, 0.14), clamp(k.g * 1.5 - 0.55, 0.0, 1.0)), soil_); col = mix(col, mud * 0.5, clamp(k.r * 1.15, 0.0, 0.85)); col = mix(col, mix(col, mud, 0.7) * 0.92, clamp(k.b, 0.0, 0.8));
	vec2 px = 1.0 / vec2(textureSize(g_marks, 0)), o = wpos.xz / g_size; vec2 rut = vec2(texture(g_marks, o + vec2(px.x, 0.0)).r - texture(g_marks, o - vec2(px.x, 0.0)).r, texture(g_marks, o + vec2(0.0, px.y)).r - texture(g_marks, o - vec2(0.0, px.y)).r);
	float wet = max(smoothstep(-0.72, -1.05, wpos.y), damp * 0.9 * (1.0 - soil_)); col *= mix(1.0, 0.5, wet); r.xy *= 1.0 - damp;
	NORMAL = normalize((VIEW_MATRIX * vec4(normalize(wn + vec3(r.x, 0.0, r.y) * 0.9 + vec3(rut.x, 0.0, rut.y) * 0.9), 0.0)).xyz);
	if (grid > 0.0) { vec2 e = abs(fract(wpos.xz / 4.0 - 0.5) - 0.5) * 4.0 / fwidth(wpos.xz); col = mix(vec3(0.9), col, clamp(min(e.x, e.y), 0.72, 1.0)); }
	if (zone.z > 0.0) { vec2 v = wpos.xz - zone.xy; float a = fract(atan(v.x, v.y) / TAU + 1.0) * 64.0; int i = int(a); float e = length(v) - mix(edge[i & 63], edge[(i + 1) & 63], fract(a)); float line = smoothstep(0.35 + fwidth(e), 0.35, abs(e)); col = mix(col * (e > 0.0 ? 0.55 : 1.0), vec3(0.95, 0.68, 0.22), line); }
	float fog = fog_at(wpos); ALBEDO = col * fog; ROUGHNESS = mix(0.95, 0.22, wet * 0.85); SPECULAR = 0.3 * fog; AO = clamp(r.z * 1.15, 0.0, 1.0); AO_LIGHT_AFFECT = 0.45;
}
