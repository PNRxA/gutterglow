shader_type spatial;
render_mode unshaded, cull_disabled;
// A fighter as an engraving: black, with lines where light falls. Veins of light grow over it from the heart.
#include "res://shaders/wight/haze.gdshaderinc"

uniform sampler2D tex_a : filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D tex_b : filter_linear_mipmap_anisotropic, repeat_disable;
uniform vec3 tint;
uniform vec3 tint2;
uniform vec3 tint3;
uniform float size = 1.0;
uniform float fill = 0.0;
uniform float gulp = 0.0;
uniform float hurt = 0.0;
uniform float charge = 0.0;
uniform float over = 0.0;
uniform float wight = 0.0;
uniform float shown = 0.0;
uniform float time = 0.0;
uniform float shape_only = 0.0;      // for judging silhouettes
uniform float facing = 1.0;
uniform float sign = 1.0;
uniform float ghost = 0.0;            // an empty shape: comes down and frays

varying flat float part;
varying float way;
varying float open;
varying float torn;
varying vec3 rest;
varying vec3 nw;

void vertex() {
	part = CUSTOM0.x;
	way = CUSTOM1.z;
	open = CUSTOM1.x;
	torn = CUSTOM1.w;
	rest = CUSTOM2.xyz;
	VERTEX.y -= ghost * ghost * (0.5 + 0.12 * VERTEX.y);
	nw = (MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz;
}

void fragment() {
	// a mirrored figure turns its triangles round
	bool outside = FRONT_FACING == (facing > 0.0);
	vec4 a = texture(tex_a, UV);
	if (ghost > 0.0 && noise3(rest * vec3(23.0, 5.0, 23.0) / size) * 0.7 + 0.3 * a.b < ghost * 1.25 - 0.12) {
		discard;
	}
	vec4 b = texture(tex_b, UV);
	bool head = part > 0.5 && part < 1.5 || part > 5.5 && part < 6.5;
	bool cloth = part > 2.5 && part < 3.5;
	float when = a.g * 1.4;
	// texels in a pixel: far away, lines become an even tone
	float dense = max(length(dFdx(UV)), length(dFdy(UV))) * 1536.0;
	float aa = clamp(0.16 * dense, 0.05, 0.5);
	vec3 n = normalize(nw + vec3(1e-6)) * (outside ? 1.0 : -1.0);
	float face = clamp(abs(dot(normalize(NORMAL), VIEW)), 0.0, 1.0);   // beyond 1 by a hair, pow gives NaN and the glow a white disc

	// the wight's trunk opens; what holds it together are the veins
	float gap = b.b * smoothstep(0.35, 1.0, wight);
	float web = max(a.r * 1.5, b.r * 0.55) + 0.28 * sin(rest.y * 34.0 / size + 3.0 * sin(rest.x * 11.0 / size + rest.z * 9.0));
	float hole = gap - 0.30 - 0.62 * web;
	if (hole > 0.0) {
		discard;
	}
	float lip = smoothstep(-0.16, 0.0, hole) * step(0.2, gap);

	// --- ink: lines get broader and more of them are drawn where there is light
	float key = max(dot(n, normalize(vec3(-0.45, 0.80, 0.25))), 0.0);
	float back = pow(1.0 - face, 2.2);
	float sky = 0.5 + 0.5 * n.y;
	float lum = (0.10 + 0.62 * key * key + 0.75 * back * sky + 0.10 * sky) * mix(0.45, 1.0, open);
	if (head) {
		lum *= 0.55;
	}
	float rank = a.a;
	float broad = clamp(lum * 1.25 - rank * 0.55, 0.0, 1.0);
	float line = smoothstep(1.0 - broad - aa, 1.0 - broad + aa, a.b) * smoothstep(0.0, 0.06, broad);
	vec3 bone = mix(vec3(0.62, 0.60, 0.50), tint, 0.34);
	vec3 c = vec3(0.0035, 0.0038, 0.0042) + bone * line * (0.09 + 0.72 * lum);
	c += mix(haze_at(vec3(0.0, 2.0, -30.0)), tint * 0.5, 0.35) * pow(1.0 - face, 5.0) * (0.35 + 0.65 * sky);

	// --- light
	vec3 h = mix(tint, tint2, smoothstep(0.30, 0.70, b.g));
	h = mix(h, tint3, max(wight, 0.0));
	float lead = fill * 1.09;                         // veins first
	float flesh_at = fill * 1.10 - 0.13;              // the flesh between them after
	float in_v = smoothstep(0.0, 0.10, lead - when) * step(0.004, fill);
	float in_f = smoothstep(-0.02, 0.16, flesh_at - way);
	float beat = pow(0.5 + 0.5 * sin(time * 6.0 - when * 9.0), 6.0);
	float edge = exp(-abs(lead - 0.03 - when) * 26.0) * step(0.02, fill) * (1.0 - smoothstep(1.0, 1.1, fill) * 0.7);
	float near = b.r;
	float width = 0.20 + 0.16 * in_v + 0.10 * gulp + 0.12 * over + 0.12 * charge + 0.08 * wight;
	float vein = smoothstep(1.0 - width - aa, 1.0 - width + aa * 0.6, a.r) * in_v;
	float core = smoothstep(0.80 - 0.2 * wight, 1.0, a.r) * in_v;
	float glow = near * near * in_v;
	float form = (0.40 + 0.60 * face) * mix(0.35, 1.0, open);
	if (head) {
		in_f *= 0.10;
		vein *= 0.35;
		core *= 0.2;
		glow *= 0.2;
	}
	vec3 deep = pow(h, vec3(1.7)) * 0.85 + h * 0.10;
	float round = smoothstep(0.08, 0.75, face);         // black towards the outline
	float flesh = in_f * (0.13 + 0.55 * near) * form * round * mix(1.0, 0.40, wight);
	vec3 l = deep * flesh * 1.15;
	l += deep * glow * 0.60 * form * round;
	// on lit flesh the engraver's lines are dark
	float dark = smoothstep(0.42 - aa, 0.42 + aa, a.b) * smoothstep(0.95, 0.35, rank);
	l *= 1.0 - 0.78 * dark * (1.0 - vein);
	l += h * vein * (0.95 + 0.6 * edge + 0.45 * beat + 0.4 * charge);
	l += mix(h, vec3(1.0, 0.97, 0.90), 0.62) * core * (0.45 + 0.6 * beat + 0.6 * gulp + 0.25 * wight);
	l += h * lip * (1.6 + beat);
	// at the ends of torn cloth it goes out
	if (cloth) {
		l *= 1.0 - 0.45 * torn * (1.0 - wight);
	}
	c = c * (1.0 - 0.8 * in_f) + l;
	if (!outside) {
		// inside of the hollow trunk
		c = h * (0.03 + 0.10 * wight) + h * vein * 0.6;
	}

	c += bone * line * 0.35 * step(0.001, ghost) + tint * 0.10 * pow(1.0 - face, 2.0) * step(0.001, ghost);
	// the sign that says who it is; an ember when he is empty
	if (part > 6.5 && part < 7.5) {
		float on = 0.5 + 0.5 * smoothstep(0.2, 0.6, fill);
		c = mix(tint * 0.8, vec3(1.0), 0.12) * (0.55 + 0.75 * on) * (1.0 - 0.5 * a.b * step(0.4, a.b)) * sign;
	}
	// struck: the skin goes black and the bones are seen through it
	c *= 1.0 - 0.92 * smoothstep(0.25, 0.8, hurt) * (1.0 - wight);
	c += h * pow(1.0 - face, 2.5) * smoothstep(0.2, 0.8, hurt) * 1.6;
	ALBEDO = mix(c, vec3(0.002), shape_only);
}
