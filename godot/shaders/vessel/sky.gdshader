shader_type spatial;
render_mode unshaded, cull_disabled;
#include "common.gdshaderinc"
// Low cloud lit by the town, and the basin's black water, both on far sheets. COLOR.r: 0 cloud, 1 water.
varying vec3 wp;
void vertex() { wp = VERTEX; }
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 d = normalize(wp - cam);
	if (COLOR.r < 0.5) {
		vec4 a = texture(noise, vec3(wp.x * 0.006 + now * 0.002, wp.y * 0.013, 0.3 + now * 0.003));
		vec4 b = texture(noise, vec3(wp.x * 0.021 + now * 0.004, wp.y * 0.04, 0.7));
		float cl = smoothstep(0.32, 0.72, a.x * 0.65 + b.x * 0.35);
		vec3 c = mix(vec3(0.003, 0.006, 0.009), vec3(0.017, 0.026, 0.028), cl * exp(-max(wp.y, 0.0) * 0.012));
		ALBEDO = haze(c, cam, wp);
	} else {
		if (cam.y < 0.0) { discard; }
		vec4 a = texture(noise, vec3(wp.x * 0.12, now * 0.06, wp.z * 0.05));
		vec4 b = texture(noise, vec3(wp.x * 0.45, now * 0.11, wp.z * 0.20));
		vec3 n = normalize(vec3((a.x - 0.5) * 0.10 + (b.x - 0.5) * 0.08, 1.0, (a.y - 0.5) * 0.35 + (b.y - 0.5) * 0.30));
		vec3 r = reflect(d, n);
		vec3 c = air_colour(vec3(r.x, abs(r.y), r.z)) * 1.1;
		// lamps draw long tracks on it
		for (int i = 0; i < LAMPS; i++) {
			if (i == 1 || i == 2) { continue; }
			vec3 l = normalize(LP[i] - wp);
			float s = max(dot(r, l), 0.0);
			c += LC[i] * (pow(s, 500.0) * 0.020 + pow(s, 50.0) * 0.0022);
		}
		ALBEDO = haze(c * (0.6 + 0.4 * b.z), cam, wp);
	}
}
