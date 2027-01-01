shader_type spatial;
render_mode unshaded, cull_disabled;
// What a wight grows beside its mesh: limbs, bones, strips, wings, eyes. COLOR: hue at half strength, kind / 8.
#include "res://shaders/wight/haze.gdshaderinc"
uniform float time = 0.0;
uniform float shape_only = 0.0;      // for judging silhouettes
varying vec3 nw;
varying vec3 w;
varying flat float kind;
varying vec3 hue;

void vertex() {
	nw = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
	w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	kind = round(COLOR.a * 8.0);
	hue = COLOR.rgb * 2.0;
}

float vein(vec2 p, float aa) {
	// jagged lines that run along x, join and part
	float a = p.y + 0.55 * noise3(vec3(p.x * 1.1, p.y * 0.4, 1.0)) + 0.25 * noise3(vec3(p.x * 3.7, p.y, 5.0));
	float d = abs(fract(a) - 0.5) * 2.0;
	return smoothstep(0.80 - aa, 0.97 + aa, d);
}

void fragment() {
	vec3 n = normalize(nw + vec3(1e-6));
	float face = clamp(abs(dot(normalize(NORMAL), VIEW)), 0.0, 1.0);
	n *= sign(dot(n, normalize(CAMERA_POSITION_WORLD - w)) + 1e-5);
	float key = max(dot(n, normalize(vec3(-0.45, 0.80, 0.25))), 0.0);
	float rim = pow(1.0 - face, 2.2) * (0.5 + 0.5 * n.y);
	float lum = 0.10 + 0.62 * key * key + 0.75 * rim;
	float on = clamp(max(hue.r, max(hue.g, hue.b)) * 1.4, 0.0, 1.0);
	vec3 pale = mix(vec3(0.62, 0.60, 0.50), hue, 0.45 * on);
	vec3 c = vec3(0.0035, 0.0038, 0.0042);
	float beat = pow(0.5 + 0.5 * sin(time * 6.0 - UV.x * 5.0), 6.0);
	if (kind < 1.5) {
		float f = UV.y * 9.0 + 0.7 * noise3(w * 9.0);
		float aa = clamp(fwidth(f) * 1.5, 0.05, 1.0);
		float line = smoothstep(1.0 - lum - aa, 1.0 - lum + aa, abs(fract(f) - 0.5) * 2.0);
		c += pale * line * (0.08 + 0.6 * lum);
		float v = vein(vec2(UV.x * 7.0, UV.y * 3.0), clamp(fwidth(UV.y * 3.0), 0.0, 0.5));
		c += hue * v * (0.55 + 0.6 * beat);
	} else if (kind < 2.5) {
		// bone: bright where it faces us, black at its edge, cracks along it
		float f = UV.y * 6.0 + noise3(w * 14.0);
		float crack = smoothstep(0.86, 0.96, abs(fract(f) - 0.5) * 2.0);
		float lit = smoothstep(0.25, 0.95, face);
		float pits = noise3(w * 21.0) * 0.6 + noise3(w * 47.0) * 0.4;
		c += pow(hue, vec3(1.45)) * (0.07 + 0.52 * lit * (0.4 + 0.9 * pits)) + mix(hue, vec3(1.0, 0.97, 0.88) * on, 0.5) * pow(lit, 5.0) * smoothstep(0.35, 0.7, pits) * (0.45 + 0.40 * beat);
		c += pale * rim * 0.5 * (1.0 - on);
		c *= 1.0 - 0.75 * crack;
	} else if (kind < 3.5) {
		// cloth: eaten away towards its end
		float e = abs(UV.y - 0.5) * 2.0;
		float t = noise3(vec3(UV.x * 16.0, UV.y * 3.5, floor(hue.g * 40.0))) * 0.7 + noise3(vec3(UV.x * 47.0, UV.y * 9.0, 2.0)) * 0.3;
		if (e > 1.02 - 0.75 * UV.x * t || t < UV.x * 0.55 - 0.12) {
			discard;
		}
		float f = UV.y * 6.0 + 1.3 * noise3(vec3(UV.x * 7.0, UV.y * 2.0, 3.0));
		float aa = clamp(fwidth(f) * 1.5, 0.05, 1.0);
		float line = smoothstep(1.0 - lum - aa, 1.0 - lum + aa, abs(fract(f) - 0.5) * 2.0);
		c += pale * line * (0.10 + 0.55 * lum);
		float v = vein(vec2(UV.x * 9.0, UV.y * 2.0), clamp(fwidth(UV.y * 2.0), 0.0, 0.5));
		c += hue * v * 0.62 * (1.0 - 0.6 * UV.x);
		c += hue * 0.045;
	} else if (kind < 4.5) {
		// membrane: u along the edge (+ 2 for each wing), v outwards; holes and a burnt edge
		float a = fract(UV.x * 0.5) * 2.0;
		float r = UV.y;
		vec3 q = vec3(a * 7.0, r * 5.0, floor(UV.x * 0.5) * 9.0);
		float t = noise3(q * vec3(2.0, 1.4, 1.0)) * 0.6 + noise3(q * vec3(5.0, 3.1, 1.0)) * 0.4;
		float hole = t - 0.36 - 0.62 * smoothstep(1.0, 0.45, r);
		if (hole < -0.55 + 0.55 * smoothstep(0.55, 1.05, r)) {
			discard;
		}
		float burnt = smoothstep(0.07, 0.0, hole + 0.55 - 0.55 * smoothstep(0.55, 1.05, r)) * smoothstep(0.5, 0.75, r);
		// fine scales that run outwards, like engraving, and dark bands where it folds
		float f = a * 64.0 + 2.2 * noise3(q * 1.3) + 1.5 * noise3(vec3(a * 9.0, r * 3.0, 2.0));
		float aa = clamp(fwidth(f) * 1.3, 0.05, 1.0);
		float line = smoothstep(0.62 - aa, 0.62 + aa, abs(fract(f) - 0.5) * 2.0);
		float thin = noise3(q * vec3(1.1, 0.8, 1.0) + 4.0);
		float band = 0.45 + 0.55 * smoothstep(0.35, 0.65, noise3(vec3(a * 3.0, r * 9.0, floor(UV.x * 0.5))));
		c += hue * hue * 0.13 * thin * thin * 2.2 * band * (0.25 + 0.75 * line) * (0.6 + 0.9 * (1.0 - r));
		c += pale * line * 0.030 * (0.3 + lum) * band;
		c += hue * burnt * 0.75;
	} else {
		// an eye: lid and gaze are in the whole numbers
		vec2 whole = floor(UV);
		vec2 p = (fract(UV) - 0.5) / 0.49;
		float lid = mod(whole.x, 32.0) / 30.0;
		vec2 gaze = (vec2(floor(whole.x / 32.0), whole.y) / 30.0 - 0.5) * 2.0;
		p *= 1.25;
		float wide = 1.0 - p.x * p.x;
		float up = 0.74 * lid * wide, dn = -0.58 * lid * wide;
		float in_lid = min(up - p.y, p.y - dn);
		float d = length(p * vec2(0.92, 1.25));
		float ring = 0.96 + 0.13 * noise3(vec3(p * 2.2, whole.x)) + 0.05 * noise3(vec3(p * 9.0, 1.0));
		if (d > ring) {
			discard;
		}
		// the spot itself, rings of scales
		float rays = 0.5 + 0.5 * sin(atan(p.y, p.x) * 46.0);
		c = vec3(0.004) + hue * hue * (0.10 + 0.16 * rays * smoothstep(0.55, 1.0, d));
		c *= 0.5 * smoothstep(0.0, 0.4, lid);
		c += hue * smoothstep(0.10, 0.0, abs(d - ring + 0.05)) * 0.10;
		float seam = smoothstep(0.045, 0.0, abs(in_lid)) * smoothstep(1.0, 0.85, abs(p.x));
		c += hue * seam * (0.35 + 0.9 * lid);
		if (in_lid > 0.0 && lid > 0.02) {
			vec2 e = p - gaze * vec2(0.34, 0.20);
			float i = length(e);
			float ang = atan(e.y, e.x);
			float fib = 0.5 + 0.5 * sin(ang * 23.0 + 3.0 * sin(ang * 5.0));
			// no white in it: wet and dark, and the iris glows
			vec3 white = (hue * 0.10 + vec3(0.035, 0.028, 0.030)) * (1.0 - 0.6 * smoothstep(0.2, 1.0, abs(p.x)));
			white *= 0.45 + 0.55 * smoothstep(0.0, 0.20, in_lid);
			// fine veins in the white
			white = mix(white, hue * 0.45, 0.8 * smoothstep(0.80, 0.97, abs(fract(ang * 2.2 + 0.7 * noise3(vec3(p * 7.0, 1.0))) - 0.5) * 2.0) * smoothstep(0.35, 0.8, i));
			vec3 iris = mix(hue, vec3(1.0, 0.80, 0.62), 0.45 * smoothstep(0.30, 0.12, i)) * (0.30 + 1.15 * fib * smoothstep(0.05, 0.34, i));
			c = mix(iris, white, smoothstep(0.36, 0.39, i));
			c *= 1.0 - 0.85 * smoothstep(0.045, 0.0, abs(i - 0.385));
			// a slit
			float slit = length(e * vec2(2.9, 0.88));
			c = mix(vec3(0.001), c, smoothstep(0.24, 0.27, slit));
			c += vec3(0.75) * smoothstep(0.045, 0.02, length(e - vec2(-0.13, 0.15)));
		}
	}
	// flooded by its own light a little at the edge
	c += hue * pow(1.0 - face, 4.0) * 0.20 * step(kind, 3.5);
	ALBEDO = mix(c, vec3(0.002), shape_only);
}
