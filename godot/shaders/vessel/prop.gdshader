shader_type spatial;
render_mode unshaded, cull_disabled;
#include "common.gdshaderinc"
// Wet, rusted things of the yard. COLOR: r kind (0 painted steel, .25 bare rust, .5 concrete, 1 lamp), g brightness, b seed.
varying vec3 wp;
varying vec3 wn;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
}
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	if (cam.y < 0.0 && wp.y < 0.02) { discard; }
	vec3 V = normalize(cam - wp);
	vec3 N = normalize(wn);
	if (dot(N, V) < 0.0) { N = -N; }
	if (COLOR.r > 0.9) {
		ALBEDO = haze(vec3(1.0, 1.08, 0.86) * COLOR.g * 9.0, cam, wp);
	} else {
		float far = length(cam - wp);
		float s = far > 25.0 ? 0.22 : 1.0;
		vec4 a = texture(noise, wp * 0.55 * s + COLOR.b * 7.0);
		vec4 b = texture(noise, wp * 2.9 * s);
		vec4 st = texture(noise, vec3(wp.x * 2.2, wp.y * 0.16, wp.z * 2.2) * s);
		float rust = smoothstep(0.40, 0.62, a.x * 0.5 + st.y * 0.35 + b.x * 0.15 + (COLOR.r < 0.1 ? 0.0 : 0.12));
		vec3 paint = mix(vec3(0.045, 0.060, 0.062), vec3(0.075, 0.074, 0.064), step(0.5, fract(COLOR.b * 5.3)));
		vec3 base = mix(paint, mix(vec3(0.050, 0.026, 0.015), vec3(0.018, 0.014, 0.012), b.y), rust);
		if (COLOR.r > 0.4) { base = mix(vec3(0.060, 0.062, 0.058), vec3(0.020, 0.022, 0.022), smoothstep(0.4, 0.62, st.y * 0.6 + a.y * 0.4)); }
		base *= COLOR.g * (0.65 + 0.7 * b.z);
		float wet = smoothstep(0.45, 0.60, st.x);
		float rough = mix(0.55 + 0.3 * rust, 0.16, wet);
		vec3 n = normalize(N + (b.xyz - 0.5) * (0.35 + 0.3 * rust));
		vec3 dif, spc;
		shine(wp, n, V, rough, 0.1, dif, spc);
		float f = 0.04 + 0.6 * pow(max(1.0 - max(dot(n, V), 0.0), 0.0), 5.0) * (1.0 - rough);
		vec3 c = base * (dif + vec3(0.055, 0.08, 0.085) * (0.6 + 0.4 * N.y)) + spc * 0.12 + env(reflect(-V, n), rough) * f;
		ALBEDO = haze(c, cam, wp);
	}
}
