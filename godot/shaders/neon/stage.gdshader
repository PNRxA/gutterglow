shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
// Rusted steel and flaking enamel. COLOR: r value, g paint (0 bare steel, else a colour of the row), b seed, a edge light.
#include "res://shaders/neon/air.gdshaderinc"
const int N = 96;
uniform vec4 seg_a[N];
uniform vec4 seg_b[N];
uniform vec3 seg_hue[N];
uniform int segs = 0;
// feet, for the dark under them
uniform vec4 foot[8];
varying vec3 w;
varying vec3 nn;

vec3 enamel(float g) {
	int i = int(g * 8.0 + 0.5);
	if (i == 1) return vec3(0.30, 0.045, 0.040);
	if (i == 2) return vec3(0.040, 0.145, 0.165);
	if (i == 3) return vec3(0.30, 0.255, 0.18);
	if (i == 4) return vec3(0.045, 0.055, 0.120);
	if (i == 5) return vec3(0.27, 0.135, 0.030);
	return vec3(0.10);
}
void vertex() {
	w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	nn = NORMAL;
}
void fragment() {
	vec3 m = normalize(nn);
	vec3 v = normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz);
	if (dot(m, v) < 0.0) m = -m;
	vec3 p = w + COLOR.b * 37.0;
	float big = fbm(p * 0.9);
	float mid = fbm(p * vec3(3.7, 2.6, 3.7));
	float fine = noise3(p * vec3(26.0, 9.0, 26.0));
	// rain has pulled the rust down
	float runs = noise3(vec3(p.x * 13.0, p.y * 1.1, p.z * 13.0)) * (1.0 - abs(m.y));
	float rust = smoothstep(0.38, 0.62, big * 0.45 + mid * 0.45 + runs * 0.22);
	vec3 steel = mix(vec3(0.075, 0.078, 0.095), vec3(0.120, 0.048, 0.022), rust) * (0.55 + 0.7 * fine);
	vec3 base = steel;
	if (COLOR.g > 0.05) {
		float flake = smoothstep(0.44, 0.52, mid * 0.45 + big * 0.35 + fine * 0.20);
		vec3 paint = enamel(COLOR.g) * (0.75 + 0.35 * fine) * (1.0 - 0.55 * runs * runs);
		float lip = 0.0;
		base = mix(paint, steel * 0.75, flake) + paint * lip * 0.5;
	}
	base *= COLOR.r;
	float key = max(dot(m, normalize(vec3(-0.45, 0.80, -0.35))), 0.0);
	float front = max(dot(m, normalize(vec3(0.25, 0.25, 0.9))), 0.0);
	vec3 c = base * (vec3(0.20, 0.21, 0.34) * key * 2.0 + vec3(0.17, 0.15, 0.27) * front + haze(vec3(0.0, 0.1, 0.0)) * 1.3);
	c += haze(vec3(0.0, 0.02, 0.0)) * pow(clamp(1.0 - abs(dot(m, v)), 0.0, 1.0), 4.0) * 0.35;
	// worn bright where hands, boots and cables rub
	c += vec3(0.34, 0.35, 0.46) * COLOR.a * (0.55 + 0.45 * fine) * (0.65 + 0.5 * mid);
	c += lamps(w, m) * (base * 1.6 + 0.012);
	bool top = m.y > 0.8 && w.y > -0.02 && w.y < 0.02;
	if (top || (m.z > 0.7 && w.y > -1.3 && w.y < 0.01 && w.z > 1.0)) {
		// oily metal: the tubes stand in it as long smears
		vec3 bump = vec3(mid - 0.5, 0.0, fine - 0.5);
		vec3 r = reflect(-v, normalize(m + bump * (top ? 0.045 : 0.12)));
		vec3 sum = vec3(0.0);
		for (int i = 0; i < segs; i++) {
			if (seg_a[i].w < 0.004) continue;
			vec3 a = seg_a[i].xyz;
			vec3 ab = seg_b[i].xyz - a;
			// nearest place of ray and piece
			vec3 q = a - w;
			float bb = dot(ab, ab) + 1e-5, rb = dot(r, ab), rq = dot(r, q), bq = dot(ab, q);
			float t = clamp((rb * rq - bq) / max(bb - rb * rb, 1e-4), 0.0, 1.0);
			vec3 e = q + ab * t;
			float s = max(dot(e, r), 0.0);
			float dist = length(e - r * s);
			float wide = 0.02 + s * (top ? 0.05 : 0.10);
			float k = dist / wide;
			float ee = dot(e, e);
			sum += seg_hue[i] * seg_a[i].w * (exp(-k * k) * (top ? 0.34 : 0.07) + 0.016 * max(dot(m, e), 0.0) / (ee * sqrt(ee) + 0.05));
		}
		c += sum * (top ? 0.55 + 0.6 * mid : 0.5);
	}
	if (m.y > 0.8) {
		for (int i = 0; i < 8; i++) {
			vec3 q = w - foot[i].xyz;
			c *= 1.0 - foot[i].w * exp(-(q.x * q.x * 14.0 + q.z * q.z * 9.0 + q.y * q.y * 7.0));
		}
	}
	float z = max(-1.8 - w.z, 0.0);
	float far = 1.0 - exp(-z * 0.075);
	far = max(far, smoothstep(-1.4, -7.0, w.y) * 0.93);
	vec3 d = normalize(w - CAMERA_POSITION_WORLD);
	// the town stands dark against its own glow, and sinks in it further down
	float town = smoothstep(-24.0, -30.0, w.z) * mix(0.10, 0.45, smoothstep(-3.0, 3.0, w.y));
	c = mix(c, haze(d) * (0.80 + 0.3 * fbm(vec3(w.xy * 0.22, time * 0.05 + w.z))) * (1.0 - town), far);
	ALBEDO = c;
}
