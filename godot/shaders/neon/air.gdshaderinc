// Night air: what far things fade into, and noise. Shared by everything in this style.
uniform float time = 0.0;
// places that light the dust: xyz, strength; and their colours
uniform vec4 lamp[8];
uniform vec3 lamp_hue[8];

float hash3(vec3 p) {
	p = fract(p * 0.3183099 + 0.1);
	p *= 17.0;
	return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float noise3(vec3 x) {
	vec3 i = floor(x);
	vec3 f = fract(x);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(hash3(i), hash3(i + vec3(1, 0, 0)), f.x), mix(hash3(i + vec3(0, 1, 0)), hash3(i + vec3(1, 1, 0)), f.x), f.y),
		mix(mix(hash3(i + vec3(0, 0, 1)), hash3(i + vec3(1, 0, 1)), f.x), mix(hash3(i + vec3(0, 1, 1)), hash3(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
float fbm(vec3 p) {
	return noise3(p) * 0.5 + noise3(p * 2.03 + 7.1) * 0.28 + noise3(p * 4.1 + 3.3) * 0.15 + noise3(p * 8.3) * 0.07;
}
// the haze in direction d: a dirty glow of the town behind the play area, night above, a well below
vec3 haze(vec3 d) {
	float y = d.y;
	vec3 night = vec3(0.0065, 0.0075, 0.030);
	vec3 mid = vec3(0.066, 0.062, 0.175);
	vec3 low = vec3(0.205, 0.100, 0.215);
	vec3 c = mix(mid, night, smoothstep(-0.03, 0.20, y));
	c = mix(low, c, smoothstep(-0.15, 0.01, y));
	c = mix(c, vec3(0.012, 0.010, 0.040), smoothstep(-0.11, -0.27, y));
	c *= 0.50 + 0.70 * exp(-d.x * d.x * 7.0);
	return c * 0.86;
}
vec3 lamps(vec3 w, vec3 n) {
	vec3 c = vec3(0.0);
	for (int i = 0; i < 8; i++) {
		if (lamp[i].w > 0.001) {
			vec3 d = lamp[i].xyz - w;
			float r = dot(d, d);
			c += lamp_hue[i] * lamp[i].w * (0.18 + 0.82 * max(dot(n, d) / sqrt(r + 0.01), 0.0)) / (0.5 + r);
		}
	}
	return c;
}
