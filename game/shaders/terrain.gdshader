shader_type spatial;
render_mode diffuse_burley;
#include "common.gdshaderinc"
global uniform sampler2D g_ground : filter_nearest, repeat_disable;
uniform sampler2DArray layers : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float grid = 0.0;
varying vec3 wpos;
void vertex() { vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.xz = clamp(w.xz, vec2(0.0), g_size); VERTEX.y = height_at(w.xz); wpos = vec3(w.x, VERTEX.y, w.z); }
// herbe, sec, boue, route, gué, fond, roche, champ, pavé
int layer(int g) { return g == 0 ? 0 : g == 1 ? 1 : g == 3 ? 3 : g == 6 ? 6 : g == 7 ? 4 : g == 8 ? 5 : 2; }
vec4 ground(int g, vec2 p) { int l = layer(g); float s = l == 5 ? 0.26 : (l == 4 ? 0.125 : 0.3); vec4 a = texture(layers, vec3(p * s, float(l))); if (l < 2) { a = mix(a, texture(layers, vec3(p.yx * 0.071 + 0.3, float(l))), 0.4); } return a; }
void fragment() {
	vec2 p = wpos.xz; vec4 n = texture(g_noise, p * 0.021); vec4 n2 = texture(g_noise, p * 0.17); vec2 q = p + (n2.rg - 0.5) * 1.5 - 0.5; vec2 f = fract(q); ivec2 c = ivec2(floor(q)); ivec2 hi = ivec2(g_size) - 1;
	vec3 col = vec3(0.0); float h = 0.0, tot = 0.0;
	for (int k = 0; k < 4; k++) { ivec2 d = ivec2(k & 1, k >> 1); int g = int(texelFetch(g_ground, clamp(c + d, ivec2(0), hi), 0).r * 10.2 + 0.5); float w = (d.x == 1 ? f.x : 1.0 - f.x) * (d.y == 1 ? f.y : 1.0 - f.y); vec4 t = ground(g, p); w = w * pow(max(w + t.a * 0.55, 0.001), 3.0); if (g == 4 || g == 5) { t.rgb *= 0.55; } if (g < 2) { t.rgb *= mix(vec3(0.72, 0.86, 0.62), vec3(1.22, 1.12, 0.92), n.r); } col += t.rgb * w; h += t.a * w; tot += w; }
	col /= tot; h /= tot;
	vec4 k = texture(g_marks, p / g_size); vec4 mud = texture(layers, vec3(p * 0.3, 2.0)); float e = 0.5; vec3 nn = normalize(vec3(height_at(p - vec2(e, 0.0)) - height_at(p + vec2(e, 0.0)), 2.0 * e, height_at(p - vec2(0.0, e)) - height_at(p + vec2(0.0, e))));
	float slope = smoothstep(0.80, 0.62, nn.y + (n2.b - 0.5) * 0.2); col = mix(col, mud.rgb * 1.05, slope * 0.85);
	float soil = clamp(k.g * 1.9 + (n2.a - 0.5) * 0.6 * step(0.03, k.g), 0.0, 1.0); col = mix(col, mud.rgb * mix(vec3(0.95), vec3(0.17, 0.15, 0.14), clamp(k.g * 1.5 - 0.55, 0.0, 1.0)), soil);
	col = mix(col, mud.rgb * 0.5, clamp(k.r * 1.15, 0.0, 0.85)); col = mix(col, mix(col, mud.rgb, 0.7) * 0.92, clamp(k.b, 0.0, 0.8));
	float wet = smoothstep(-0.72, -1.05, wpos.y); col *= mix(1.0, 0.5, wet);
	vec2 px = 1.0 / vec2(textureSize(g_marks, 0)); float r0 = texture(g_marks, p / g_size + vec2(px.x, 0.0)).r - texture(g_marks, p / g_size - vec2(px.x, 0.0)).r, r1 = texture(g_marks, p / g_size + vec2(0.0, px.y)).r - texture(g_marks, p / g_size - vec2(0.0, px.y)).r; nn = normalize(nn + vec3(r0, 0.0, r1) * 0.9);
	vec3 dpx = dFdx(VERTEX), dpy = dFdy(VERTEX); vec3 vn = normalize((VIEW_MATRIX * vec4(nn, 0.0)).xyz); float dist = length(VERTEX); float amp = 0.055 * clamp(1.4 - dist / 60.0, 0.0, 1.0); vec3 r1v = cross(dpy, vn), r2v = cross(vn, dpx); float det = dot(dpx, r1v); vec3 gr = sign(det) * (dFdx(h) * r1v + dFdy(h) * r2v) * amp; NORMAL = normalize(abs(det) * vn - gr);
	if (grid > 0.0) { vec2 g = abs(fract(p / 4.0 - 0.5) - 0.5) * 4.0 / fwidth(p); col = mix(vec3(0.9), col, clamp(min(g.x, g.y), 0.72, 1.0)); }
	ALBEDO = col * fog_at(wpos); ROUGHNESS = mix(0.95, 0.35, wet * 0.8); SPECULAR = 0.3; AO = 0.65 + 0.35 * h; AO_LIGHT_AFFECT = 0.4;
}
