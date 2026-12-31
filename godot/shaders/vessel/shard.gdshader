shader_type spatial;
render_mode unshaded, cull_disabled;
#include "common.gdshaderinc"
// Loose pieces of the glass. COLOR: rgb light behind or in it (over 1 = hot), a: 0 at its middle, 1 on its broken edge. UV.x seed, UV.y 1 = fresh, hot
varying vec3 wp;
varying vec3 wn;
void vertex() { wp = VERTEX; wn = NORMAL; }
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	if (cam.y < 0.0 && wp.y < 0.0) { discard; }
	vec3 V = normalize(cam - wp);
	vec3 N = normalize(wn);
	if (dot(N, V) < 0.0) { N = -N; }
	vec4 b = texture(noise, wp * 3.0 + UV.x * 9.0);
	N = normalize(N + (b.xyz - 0.5) * 0.25);
	vec3 dif, spc;
	shine(wp, N, V, 0.08, 0.0, dif, spc);
	float F = 0.05 + 0.95 * pow(max(1.0 - max(dot(N, V), 0.0), 0.0), 5.0);
	vec3 c = vec3(0.003) + env(reflect(-V, N), 0.05) * (F + 0.05) + min(spc, vec3(4.0)) * 0.4;
	float e = smoothstep(0.55, 1.0, COLOR.a);
	c += COLOR.rgb * (0.07 + 0.16 * b.x + 1.8 * e * e) * (1.0 + 2.2 * UV.y);
	c += vec3(0.25, 0.31, 0.30) * e * e * 0.6;
	ALBEDO = haze(c, cam, wp);
}
