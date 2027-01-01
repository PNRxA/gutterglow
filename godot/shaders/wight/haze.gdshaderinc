// The air of the place, the same for everything in it.
uniform vec4 lamp0 = vec4(0.0);    // hearts of the two fighters: place, how full
uniform vec3 lamp0_hue = vec3(0.0);
uniform vec4 lamp1 = vec4(0.0);
uniform vec3 lamp1_hue = vec3(0.0);
uniform vec3 stir_hue = vec3(0.0);
uniform float stir = 0.0;          // 0..1: what hangs in the fog wakes up

float h31(vec3 p) {
	p = fract(p * vec3(0.1031, 0.1030, 0.0973));
	p += dot(p, p.yxz + 33.33);
	return fract((p.x + p.y) * p.z);
}
float noise3(vec3 p) {
	vec3 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h31(i), h31(i + vec3(1, 0, 0)), f.x), mix(h31(i + vec3(0, 1, 0)), h31(i + vec3(1, 1, 0)), f.x), f.y),
		mix(mix(h31(i + vec3(0, 0, 1)), h31(i + vec3(1, 0, 1)), f.x), mix(h31(i + vec3(0, 1, 1)), h31(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}

vec3 haze_at(vec3 w) {
	// one sick patch of light high behind the fight, as if a lamp still burnt somewhere; the rest is cold and drowned
	vec2 d = (w.xy - vec2(0.5, 6.0)) * vec2(0.062, 0.095);
	float k = exp(-dot(d, d));
	vec3 cold = mix(vec3(0.020, 0.034, 0.033), vec3(0.006, 0.012, 0.015), smoothstep(6.0, 26.0, w.y));
	vec3 sick = vec3(0.185, 0.180, 0.090);
	vec3 c = mix(cold, vec3(0.075, 0.098, 0.070), smoothstep(0.0, 0.45, k));
	c = mix(c, sick, smoothstep(0.30, 1.0, k));
	return c * mix(0.45, 1.0, smoothstep(-6.5, 0.5, w.y));
}
float haze_much(vec3 w) {
	return 1.0 - exp(-max(-w.z - 2.5, 0.0) / 23.0);
}

// Smooth fog without the squares of plain value noise: three turned layers.
float fog(vec2 p, float t) {
	float s = 0.0, k = 0.5;
	for (int i = 0; i < 4; i++) {
		s += k * noise3(vec3(p, t + float(i) * 7.0));
		p = mat2(vec2(0.80, 0.60), vec2(-0.60, 0.80)) * p * 1.93 + 11.3;
		k *= 0.55;
	}
	return s / 1.01;
}
// What one sees in a direction when nothing is in the way; `w` is 60 m behind the slab.
vec3 sky_at(vec3 w, float time) {
	vec3 c = haze_at(w * vec3(0.42, 0.42, 1.0) + vec3(0.0, 2.6, 0.0));
	float b = fog(w.xy * vec2(0.045, 0.085) + vec2(time * 0.05, 0.0), time * 0.03);
	c *= 0.55 + 0.95 * smoothstep(0.15, 0.85, b);
	float s = w.x + (w.y - 30.0) * 0.32;
	float k = smoothstep(0.50, 0.95, fog(vec2(s * 0.13, 1.0), time * 0.05));
	c += vec3(0.085, 0.085, 0.045) * k * smoothstep(-6.0, 26.0, w.y) * 0.8;
	return c;
}
vec3 behind(vec3 w, vec3 eye) {
	vec3 d = w - eye;
	return eye + d * ((60.0 + eye.z) / max(-d.z, 0.5));
}
