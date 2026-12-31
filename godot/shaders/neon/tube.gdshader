shader_type spatial;
render_mode unshaded, cull_back, shadows_disabled;
// Glass tubes, lit and dead, and their metal. COLOR.rgb is the gas, COLOR.a half the light; UV: way along, kind.
#include "res://shaders/neon/air.gdshaderinc"
varying vec3 w;
varying float kind;
void vertex() {
	kind = UV.y;
	w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() {
	vec3 n = normalize(NORMAL);
	float f = clamp(dot(n, VIEW), 0.0, 1.0);
	vec3 m = (INV_VIEW_MATRIX * vec4(n, 0.0)).xyz;
	float lit = COLOR.a * 2.0;
	vec3 hue = COLOR.rgb;
	vec3 sky = haze(vec3(0.0, 0.06, 0.0));
	vec3 c;
	float far = clamp((-4.0 - w.z) / 22.0, 0.0, 0.8);
	if (kind < 0.5 || kind > 2.5) {
		// dead: milky glass that catches the haze at its edge and one hard glint above
		float edge = (1.0 - f) * (1.0 - f);
		float glint = smoothstep(0.90, 0.985, dot(m, normalize(vec3(-0.35, 0.80, 0.48))));
		vec3 dead = vec3(0.050, 0.055, 0.075) * (0.5 + 0.5 * m.y) + sky * (0.42 + 1.9 * edge) + vec3(0.30, 0.33, 0.42) * glint;
		dead += lamps(w, m) * 0.035;
		if (kind > 2.5) dead = vec3(0.060, 0.056, 0.066) * (0.6 + 0.5 * m.y) + sky * 0.15 * edge + vec3(0.25, 0.27, 0.34) * glint + lamps(w, m) * 0.03;
		// burning: a white column in a coloured skin
		float core = smoothstep(0.42, 0.98, f);
		vec3 hot = hue * (1.05 + 0.65 * f) + mix(hue, vec3(1.0), 0.66) * core * 1.15;
		// the gas is not quite even
		hot *= 0.94 + 0.06 * sin(UV.x * 90.0 - time * 23.0);
		c = mix(dead, vec3(0.0), min(lit * 1.5, 1.0)) + hot * lit;
	} else {
		float up = 0.5 + 0.5 * m.y;
		c = (kind < 1.5 ? vec3(0.06, 0.055, 0.06) : vec3(0.008)) * up + sky * pow(1.0 - f, 3.0) * 0.8;
		c += lamps(w, m) * (kind < 1.5 ? 0.05 : 0.01);
	}
	c = mix(c, haze(normalize(w - CAMERA_POSITION_WORLD)), far * (1.0 - min(lit * 0.8, 0.75)));
	ALBEDO = c;
}
