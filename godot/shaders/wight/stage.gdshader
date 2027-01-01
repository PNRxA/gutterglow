shader_type spatial;
render_mode unshaded, cull_disabled;
// Everything of the place that is solid: engraved like the figures, but in the grey of the haze.
#include "res://shaders/wight/haze.gdshaderinc"
uniform float time = 0.0;
uniform float swing_top = 40.0;
uniform float swing = 0.0;
varying vec3 w;
varying vec3 n;
varying vec4 stuff;

void vertex() {
	vec4 p = MODEL_MATRIX * vec4(VERTEX, 1.0);
	stuff = COLOR;
	float h = max(swing_top - p.y, 0.0);
	// what hangs swings, slower the larger it is; it shudders when it wakes
	float a = COLOR.g * (sin(time * 0.42 + p.z * 0.05) * 0.018 + sin(time * 0.23) * 0.012);
	p.x += h * a * swing + COLOR.g * (1.0 - swing) * 0.06 * sin(time * 1.3 + p.x * 2.0) * clamp(-p.y, 0.0, 3.0);
	p.z += h * a * 0.35 * swing;
	p.y += swing * stir * 0.5 * smoothstep(4.0, 16.0, p.y) + swing * stir * 0.05 * sin(time * 31.0);
	w = p.xyz;
	n = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
	VERTEX = (VIEW_MATRIX * p).xyz;
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
	POSITION = PROJECTION_MATRIX * vec4(VERTEX, 1.0);
}

vec3 near_lamp(vec4 l, vec3 hue, vec3 m) {
	vec3 d = l.xyz - w;
	float r = dot(d, d);
	return hue * l.w * (0.25 + 0.75 * max(dot(m, normalize(d)), 0.0)) / (0.6 + r * 0.8);
}

void fragment() {
	vec3 m = normalize(n) * (FRONT_FACING ? 1.0 : -1.0);
	vec3 v = normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz);
	float key = max(dot(m, normalize(vec3(-0.35, 0.85, -0.25))), 0.0);
	float rim = pow(clamp(1.0 - abs(dot(m, v)), 0.0, 1.0), 3.0);
	float lum = 0.10 + 0.70 * key + 0.35 * rim * (0.5 + 0.5 * m.y);
	// strokes across the form
	vec2 q = abs(m.y) > 0.7 ? w.xz : vec2(w.x * abs(m.z) + w.z * abs(m.x), w.y);
	float grain = noise3(w * vec3(1.7, 1.7, 1.7));
	float dirt = noise3(w * vec3(4.3, 2.1, 5.1)) * 0.6 + noise3(w * vec3(11.0, 6.0, 13.0)) * 0.4;
	float f = (UV.x * 1.2 + q.x * 1.6 + q.y * 2.4) * 2.6 + UV.y * 14.0 * step(0.001, stuff.g + step(1.1, UV.x + UV.y)) + grain * 3.0 + dirt * 1.3;
	float aa = clamp(fwidth(f) * 1.2, 0.05, 1.0);
	float tri = abs(fract(f) - 0.5) * 2.0;
	float line = smoothstep(1.0 - lum - aa, 1.0 - lum + aa, tri);
	line = mix(line, lum, smoothstep(0.5, 1.0, aa));
	float wet = noise3(w * vec3(0.9, 0.5, 1.6) + 7.0);
	float flat_top = smoothstep(0.8, 0.95, m.y) * smoothstep(-0.3, 0.0, w.y) * step(w.z, 3.0) * step(-3.0, w.z);
	vec3 c = vec3(0.72, 0.78, 0.66) * stuff.r * mix(1.0, 0.62, flat_top) * (0.10 + 0.55 * lum * mix(0.22, 1.15, line)) * (0.25 + 0.75 * grain + 0.75 * dirt * dirt);
	// standing water between the stones gives back the haze
	c += haze_at(vec3(w.x * 2.0, 6.0, 0.0)) * flat_top * smoothstep(0.58, 0.66, wet + 0.10 * dirt) * 0.34;
	c *= mix(1.0, 0.45, flat_top * smoothstep(0.40, 0.58, wet + 0.10 * dirt));
	c += (near_lamp(lamp0, lamp0_hue, m) + near_lamp(lamp1, lamp1_hue, m)) * (0.10 + 0.5 * stuff.r) * (0.6 + 0.9 * line + flat_top * 0.8);
	// the edge one must not fall off
	float lip = stuff.b * smoothstep(-0.075, -0.02, w.y - floor(w.y / 3.95 + 0.2) * 3.95) * step(0.5, m.z);
	c += vec3(0.55, 0.57, 0.42) * lip * (0.55 + 0.45 * grain);
	float far = haze_much(w) * (1.0 - 0.42 * swing);
	vec3 air = haze_at(mix(w, w * 0.42 + vec3(0.0, 2.6, 0.0), smoothstep(-28.0, -60.0, w.z)));
	c = mix(c, air, far * 0.93);
	// down to the water everything drowns in haze
	c = mix(c, haze_at(vec3(w.x, -6.0, 0.0)) * 0.8, smoothstep(-1.2, -5.0, w.y) * 0.75);
	// far away things are only a little darker than the fog behind them, and stand in it up to the waist
	float deep = smoothstep(-26.0, -50.0, w.z);
	float veil = mix(0.0, 0.80, deep) + (1.0 - mix(0.0, 0.80, deep)) * smoothstep(3.5, -4.5, w.y) * smoothstep(-12.0, -40.0, w.z) * 0.9;
	c = mix(c, sky_at(behind(w, CAMERA_POSITION_WORLD), time), veil);
	// the dead lamp over there has something in it after all
	if (swing > 0.5) {
		float e = distance(w, vec3(1.0, 4.4, -20.2));
		c += stir_hue * stir * (0.5 * exp(-e * e * 0.12) + 0.05 * exp(-e * 0.3)) * (0.75 + 0.25 * sin(time * 47.0)) * (0.25 + 1.0 * line * (0.4 + 0.6 * rim)) * (0.7 - 0.5 * m.y);
	}
	ALBEDO = c;
}
