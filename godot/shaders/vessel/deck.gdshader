shader_type spatial;
render_mode unshaded, cull_back;
#include "common.gdshaderinc"
// The slab: a piece cut out of a ship's deck. Plates, weld seams, studs, water with rain in it, and what has been spilt.
uniform sampler2D mirror : filter_linear, repeat_disable;
uniform sampler2D spilt : filter_linear, repeat_disable;
uniform vec3 hue[4];          // both colours of both fighters
uniform vec4 body[4];         // things that stand: x, z, radius, strength; for the dark under them
uniform float rainy = 1.0;
varying vec3 wp;
varying vec3 wn;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = NORMAL;
}
// rings of falling drops: slope of the water
vec2 rings(vec2 p, float scale, float shift, float t) {
	vec2 q = p * scale + shift;
	vec2 c = floor(q);
	vec2 s = vec2(0.0);
	for (int i = 0; i < 9; i++) {
		vec2 o = vec2(float(i % 3), float(i / 3)) - 1.0;
		ivec3 id = ivec3(ivec2(c + o), int(shift * 10.0));
		vec3 h = hash3(id);
		float clock = t * (0.9 + 0.5 * h.z) + h.x * 9.0;
		vec3 g = hash3(id + ivec3(0, 0, int(floor(clock)) * 7 + 3));
		float a = fract(clock);
		vec2 d = c + o + 0.2 + 0.6 * g.xy - q;
		float r = length(d);
		float e = (r - a * 0.95) * 16.0;
		s += d / max(r, 0.02) * sin(e * 1.5) * exp(-e * e * 0.35) * (1.0 - a) * (1.0 - a) * step(0.25, g.z);
	}
	return s;
}
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 V = normalize(cam - wp);
	vec3 N = normalize(wn);
	vec4 a = texture(noise, wp * vec3(0.33, 1.0, 0.33));
	vec4 b = texture(noise, wp * 2.7);
	vec4 m = texture(noise, wp * 9.0);
	vec3 c;
	if (N.y > 0.5) {
		vec2 p = wp.xz;
		// plates two metres by 1.3, welded; one row of studs along each seam
		vec2 g = vec2(p.x / 2.0, (p.y + 0.35) / 1.3);
		vec2 id = floor(g + vec2(0.5 * mod(floor(g.y), 2.0), 0.0));
		vec2 f = fract(g + vec2(0.5 * mod(floor(g.y), 2.0), 0.0));
		vec2 e = min(f, 1.0 - f) * vec2(2.0, 1.3);
		float seam = min(e.x, e.y);
		vec3 h = hash3(ivec3(ivec2(id), 5));
		float weld = smoothstep(0.035, 0.012, seam);
		// raised lozenges, worn away in the middle of the stage
		vec2 z = p * 11.0;
		vec2 zi = floor(z);
		vec2 zf = fract(z) - 0.5;
		if (mod(zi.x + zi.y, 2.0) > 0.5) { zf = zf.yx; }
		float loz = smoothstep(0.14, 0.06, abs(zf.x)) * smoothstep(0.46, 0.34, abs(zf.y)) * (1.0 - smoothstep(0.42, 0.6, a.y));
		float rust = smoothstep(0.42, 0.62, a.x * 0.6 + b.x * 0.4);
		float low = a.z * 0.75 + b.y * 0.25 + (h.x - 0.5) * 0.06;
		float pool = smoothstep(0.475, 0.515, low - loz * 0.03 + weld * 0.0);
		vec3 base = mix(vec3(0.034, 0.040, 0.042), vec3(0.046, 0.026, 0.016), rust) * (0.6 + 0.8 * b.z) * (0.75 + 0.5 * h.y);
		base = mix(base, base * 0.45, pool);
		base = mix(base, vec3(0.010), weld * 0.8);
		vec2 rn = rings(p, 2.6, 0.0, now) + 0.6 * rings(p, 4.9, 3.7, now);
		vec2 slope = mix((b.xy - 0.5) * 0.30 + (m.xy - 0.5) * 0.30 + zf * loz * 0.9, rn * 0.085 * rainy + (texture(noise, vec3(p.x * 1.3, now * 0.2, p.y * 1.3)).xy - 0.5) * 0.012, pool);
		slope += rn * 0.03 * rainy * (1.0 - pool);
		vec2 wob = (texture(noise, vec3(p.x * 0.9, 0.3, p.y * 0.9)).xy - 0.5) * 0.34 + (b.xy - 0.5) * 0.13;
		vec4 fl = texture(spilt, vec2((p.x + wob.x + 8.0) / 16.0, (p.y + wob.y + 4.2) / 5.9)) * 1.6;
		float amount = fl.r + fl.g + fl.b;
		float line = 0.26 + 0.22 * (b.w - 0.5) + 0.16 * (m.x - 0.5);
		float liquid = smoothstep(line, line + 0.05, amount);
		vec2 e1 = vec2(1.0 / 640.0, 0.0), e2 = vec2(0.0, 1.0 / 236.0);
		vec2 uv0 = vec2((p.x + wob.x + 8.0) / 16.0, (p.y + wob.y + 4.2) / 5.9);
		vec2 fg = vec2(dot(texture(spilt, uv0 + e1).rgb - texture(spilt, uv0 - e1).rgb, vec3(1.0)), dot(texture(spilt, uv0 + e2).rgb - texture(spilt, uv0 - e2).rgb, vec3(1.0)));
		slope = mix(slope, -fg * 0.5 * smoothstep(1.0, 0.3, amount) + rn * 0.06, liquid);
		vec3 n = normalize(vec3(slope.x, 1.0, slope.y));
		float rough = mix(0.42 + 0.25 * rust - 0.12 * loz, 0.03, max(pool, liquid));
		vec3 dif, spc;
		shine(wp, n, V, max(rough, 0.05), 0.0, dif, spc);
		float dark = 1.0;
		for (int i = 0; i < 4; i++) {
			vec2 d = (p - body[i].xy) * vec2(1.0, 1.6);
			dark *= 1.0 - body[i].w * exp(-dot(d, d) / (body[i].z * body[i].z));
		}
		// the mirrored picture, spread along the line of sight where the steel is rough
		vec2 uv = vec2(SCREEN_UV.x, 1.0 - SCREEN_UV.y) + slope * vec2(0.10, 0.22) * vec2(1.0, 1.0);
		vec3 r = vec3(0.0);
		float ws = 0.0;
		float wide = mix(0.070, 0.004, max(pool, liquid));
		for (int i = 0; i < 9; i++) {
			float k = (float(i) - 4.0 + (m.w - 0.5)) / 4.0;
			float w = exp(-k * k * 2.0);
			r += min(texture(mirror, uv + vec2(k * wide * 0.10 * (m.z - 0.5) * 4.0, k * wide)).rgb, vec3(6.0)) * w;
			ws += w;
		}
		r /= ws;
		float fr = 0.03 + 0.97 * pow(max(1.0 - max(dot(n, V), 0.0), 0.0), 5.0);
		fr = mix(fr * 0.42 * (1.0 - 0.5 * rust), fr, max(pool, liquid)) ;
		c = base * (dif * dark + vec3(0.05, 0.065, 0.068) * dark) + r * fr * mix(1.0, dark, 0.35) + spc * mix(0.10, 0.35, pool);
		if (amount > 0.01) {
			vec3 q = fl.rgb / amount;
			float ink = smoothstep(0.34, 0.70, texture(noise, vec3(p.x * 0.7, now * 0.05, p.y * 0.7)).x * 0.75 + b.x * 0.25);
			vec3 hu = q.r * mix(hue[0], hue[1], ink) + q.g * mix(hue[2], hue[3], ink) + q.b * vec3(1.0, 0.98, 0.8);
			float rim = smoothstep(line + 0.16, line + 0.02, amount);
			float deep = clamp((amount - line) * 1.2, 0.0, 1.0);
			c = mix(c, neon(hu, 0.10 + 0.34 * deep + 0.24 * rim) + r * fr * 0.6 + spc * 0.3, liquid * 0.94);
			c += hu * smoothstep(0.0, line, amount) * (1.0 - liquid) * 0.10;
		}
		// worn bright rim at the edge one falls from
		float ed = min(8.0 - abs(p.x), 1.7 - p.y);
		c += vec3(0.30, 0.37, 0.36) * smoothstep(0.045, 0.02, ed) * (0.7 + 0.5 * a.y);
	} else {
		// the cut: bright steel at the top, slag and rust runs beneath
		float d = -wp.y;
		vec4 st = texture(noise, vec3(wp.x * 2.6, wp.y * 0.22, wp.z * 2.6));
		float rust = smoothstep(0.38, 0.58, st.y * 0.6 + b.x * 0.4);
		vec3 base = mix(vec3(0.055, 0.060, 0.060), vec3(0.055, 0.028, 0.015), rust) * (0.5 + b.z);
		vec3 n = normalize(N + (b.xyz - 0.5) * 0.5 + (m.xyz - 0.5) * 0.4);
		vec3 dif, spc;
		shine(wp, n, V, 0.35, 0.15, dif, spc);
		c = base * (dif + vec3(0.13, 0.17, 0.17)) + spc * 0.2 + env(reflect(-V, n), 0.35) * 0.08;
		c *= mix(1.6, 0.8, smoothstep(0.10, 0.5, d));
		c += vec3(0.42, 0.52, 0.50) * smoothstep(0.040, 0.022, d) * (0.55 + 0.6 * smoothstep(0.35, 0.65, b.x));
		// studs under the edge, notches of the torch
		vec2 rv = vec2((fract(wp.x * 2.5) - 0.5) / 2.5, d - 0.13);
		float rr = length(rv);
		c += vec3(0.055, 0.07, 0.07) * smoothstep(0.030, 0.022, rr) * smoothstep(-0.03, 0.03, -rv.y + rv.x * 0.4);
		c *= 1.0 - 0.5 * smoothstep(0.040, 0.030, rr) * smoothstep(0.024, 0.032, rr);
		c += vec3(0.02, 0.026, 0.026) * smoothstep(0.02, 0.0, abs(d - 0.24)) * (0.3 + b.x);
	}
	ALBEDO = haze(c, cam, wp);
}
