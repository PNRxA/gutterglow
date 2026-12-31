shader_type spatial;
render_mode unshaded, cull_back, shadows_disabled;
// Soot, rubber, burnt enamel: it swallows light. What is seen of it is the haze at its edge and its own tubes.
#include "res://shaders/neon/air.gdshaderinc"
const int N = 64;
// the lit pieces of the drawing: one end and light; other end and gas
uniform vec4 seg_a[N];
uniform vec4 seg_b[N];
uniform int segs = 0;
uniform vec3 hue1;
uniform vec3 hue2;
uniform float gulp = 0.0;
varying vec3 w;
varying vec3 rest;
varying vec4 c0;
varying float open;
varying float seed;

void vertex() {
	w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	rest = CUSTOM2.xyz;
	c0 = CUSTOM0;
	open = CUSTOM1.x;
	seed = CUSTOM1.y;
}

void fragment() {
	vec3 n = normalize(NORMAL);
	vec3 m = normalize((INV_VIEW_MATRIX * vec4(n, 0.0)).xyz);
	vec3 v = normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz);
	float f = clamp(dot(n, VIEW), 0.0, 1.0);
	float cloth = step(2.5, c0.x) * step(c0.x, 3.5);
	float hard = step(3.5, c0.x) * step(c0.x, 4.5) + step(4.5, c0.x) * step(c0.x, 5.5) + step(7.5, c0.x);
	float soot = fbm(rest * vec3(9.0, 7.0, 9.0));
	float grit = fbm(rest * 46.0);
	// scratches in the enamel
	float sc = smoothstep(0.70, 0.76, noise3(vec3(rest.x * 12.0 + rest.y * 60.0, rest.y * 9.0 - rest.x * 22.0, rest.z * 14.0)));
	vec3 base = vec3(0.0045, 0.0045, 0.0065) * (0.5 + 0.9 * soot) + vec3(0.010, 0.0055, 0.0035) * hard * smoothstep(0.45, 0.7, soot);
	base += vec3(0.020) * sc * hard;
	base *= mix(0.45, 1.0, open);
	float gloss = mix(0.25, 0.9, hard) * (1.0 - cloth) * smoothstep(0.75, 0.35, grit);
	vec3 air = haze(vec3(0.0, 0.04, 0.0));
	// cold light from above and behind, the haze round the edge
	float key = max(dot(m, normalize(vec3(-0.45, 0.80, -0.35))), 0.0);
	float rim = pow(1.0 - f, 3.2);
	vec3 c = base * (0.45 + 0.8 * m.y * m.y) + vec3(0.015, 0.017, 0.040) * key * key * (0.35 + 0.65 * open) * (0.6 + 0.7 * grit);
	c += air * rim * (0.75 + 0.45 * m.y) * open * 1.15;
	c += vec3(0.020, 0.021, 0.040) * gloss * pow(max(dot(reflect(-v, m), normalize(vec3(-0.3, 0.85, 0.4))), 0.0), 18.0) * 4.0;
	// its own light
	vec3 r = reflect(-v, m);
	vec3 pool = vec3(0.0);
	vec3 shine = vec3(0.0);
	for (int i = 0; i < segs; i++) {
		float lit = seg_a[i].w;
		if (lit < 0.004) {
			continue;
		}
		vec3 a = seg_a[i].xyz;
		vec3 ab = seg_b[i].xyz - a;
		float t = clamp(dot(w - a, ab) / max(dot(ab, ab), 1e-5), 0.0, 1.0);
		vec3 d = a + ab * t - w;
		float q = dot(d, d);
		vec3 dir = d / sqrt(q + 1e-5);
		vec3 hue = seg_b[i].w < 0.5 ? hue1 : hue2;
		pool += hue * lit * max(dot(m, dir) * 0.8 + 0.2, 0.0) / (q * 34.0 + 0.055) * exp(-q * 26.0);
		shine += hue * lit * pow(max(dot(r, dir), 0.0), 26.0) / (q * 20.0 + 0.10);
	}
	float take = (0.030 + 0.030 * soot + 0.02 * sc) * mix(0.5, 1.0, open);
	c += pool * take * (1.0 + 0.5 * gulp) + shine * 0.030 * gloss;
	c += lamps(w, m) * 0.009 * open;
	if (c0.x > 5.5 && c0.x < 7.5) {
		// the painted eyes and marks lie dark under the glass
		c = c * 0.7 + hue1 * 0.02;
	}
	ALBEDO = c;
}
