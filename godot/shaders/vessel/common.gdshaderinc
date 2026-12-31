// What every surface of the vessel style shares: noise, lamps, moving lights, the air between, what glass reflects.
uniform sampler3D noise : repeat_enable, filter_linear_mipmap;
// lights that move: xyz place, w size; rgb strength
uniform vec4 lp[10];
uniform vec3 lc[10];
uniform int ln = 0;
uniform float now = 0.0;

const int LAMPS = 6;
// the flood bank on the crane; two bulkhead lamps under the hatches; far quay; the torch at the ship's cut; a sodium lamp
const vec3 LP[6] = {vec3(9.5, 11.5, -25.0), vec3(-4.7, 3.55, 0.2), vec3(4.7, 3.55, 0.2), vec3(-21.0, 3.0, -30.0), vec3(-3.2, 6.6, -35.2), vec3(27.0, 0.5, -46.0)};
const vec3 LC[6] = {vec3(120.0, 178.0, 176.0), vec3(2.6, 2.5, 1.9), vec3(2.6, 2.5, 1.9), vec3(17.0, 20.0, 12.0), vec3(30.0, 42.0, 46.0), vec3(58.0, 30.0, 8.0)};

vec3 air_colour(vec3 d) {
	float up = clamp(d.y, -0.4, 0.6);
	vec3 c = mix(vec3(0.013, 0.022, 0.026), vec3(0.002, 0.004, 0.008), smoothstep(0.02, 0.5, up));
	c = mix(c, vec3(0.004, 0.008, 0.010), smoothstep(-0.02, -0.35, up));
	return c;
}
// light scattered towards the eye by haze round each lamp, all along the way (closed form), and what is left of the surface
vec3 airlight(vec3 eye, vec3 p) {
	vec3 d = p - eye;
	float len = length(d);
	d /= len;
	vec3 s = vec3(0.0);
	for (int i = 0; i < LAMPS; i++) {
		vec3 q = LP[i] - eye;
		float b = dot(q, d);
		float soft = i == 1 || i == 2 ? 0.02 : 2.0;
		float h = sqrt(max(dot(q, q) - b * b, 0.0) + soft);
		s += LC[i] * (atan((len - b) / h) + atan(b / h)) / h * (i == 1 || i == 2 ? 0.0030 : 0.0015);
	}
	return s;
}
float sq(float x) { return x * x; }
vec3 haze(vec3 c, vec3 eye, vec3 p) {
	vec3 d = p - eye;
	float len = length(d);
	float far = max(len - 9.0, 0.0);
	float k = exp(-far * 0.017);
	// it lies on the water and round the slab; above it is night
	float y = eye.y + d.y / len * min(len, 34.0);
	float low = 0.42 + 1.25 * exp(-sq((y - 1.2) / 4.2)) * (0.55 + 0.45 * exp(-sq((eye.x + d.x / len * min(len, 34.0) - 2.0) / 13.0)));
	// one broken pixel would become a star in the glow
	c = dot(c, vec3(1.0)) < 200.0 ? max(c, vec3(0.0)) : vec3(0.0);
	return c * k + air_colour(d / len) * (1.0 - k) * 1.25 * low + airlight(eye, p) * mix(0.45, 1.0, clamp(low - 0.35, 0.0, 1.0));
}
// Light of one colour that keeps its colour while it gets stronger, and turns white only when very hot.
vec3 neon(vec3 hue, float k) {
	// weak light is deep in colour, as through thick glass
	vec3 deep = hue * hue * (0.55 + 0.45 * hue);
	vec3 c = mix(deep, hue, smoothstep(0.15, 1.5, k));
	return c * (1.9 * k / (1.0 + 0.45 * k)) + (hue * 0.5 + 0.5) * 2.2 * smoothstep(1.6, 5.0, k);
}
float soft_box(vec3 d, vec3 to, vec3 right, vec2 half_size, float r) {
	float z = dot(d, to);
	if (z < 0.05) { return 0.0; }
	vec3 up = cross(to, right);
	vec2 q = abs(vec2(dot(d, right), dot(d, up)) / z) - half_size;
	float s = 0.012 + r * 0.75;
	vec2 e = 1.0 - smoothstep(vec2(-s), vec2(s), q);
	// a wide blur is weaker
	return e.x * e.y * (half_size.y + 0.02) / (half_size.y + 0.02 + r * 0.35);
}
// the yard as polished glass sees it
vec3 env(vec3 d, float r) {
	float e = mix(0.06, 0.5, r);
	vec3 c = mix(vec3(0.004, 0.006, 0.007), vec3(0.060, 0.080, 0.084), smoothstep(-e, e * 0.6, d.y));
	c *= mix(1.0, 0.18, smoothstep(0.1, 0.9, d.y));
	// behind the stage it is hazy and light, towards the watcher dark
	c *= mix(0.55, 2.1, smoothstep(0.35, -0.7, d.z));
	// gantry beams and ribs cut through it
	float a = atan(d.x, d.z);
	c *= 1.0 - (1.0 - r) * 0.65 * smoothstep(0.55, 0.75, sin(a * 11.0) * 0.5 + 0.5) * step(-0.1, d.y);
	// flood bank, behind right above
	c += vec3(15.0, 19.0, 18.5) * soft_box(d, normalize(vec3(0.42, 0.40, -0.81)), normalize(vec3(0.81, 0.0, 0.42)), vec2(0.34, 0.09), r);
	// row of old tubes over the watcher's head, two of them dead
	vec3 t = normalize(vec3(-0.35, 0.72, 0.60));
	vec3 tr = normalize(vec3(0.86, 0.0, 0.50));
	float tubes = soft_box(d, t, tr, vec2(0.85, 0.035), r) + 0.8 * soft_box(d, normalize(t + vec3(0.0, -0.17, 0.0)), tr, vec2(0.6, 0.025), r);
	float x = dot(d, tr) / max(dot(d, t), 0.05);
	tubes *= 1.0 - (1.0 - r) * smoothstep(0.03, 0.02, abs(fract(x * 2.4) - 0.5));
	c += vec3(11.0, 12.6, 11.0) * tubes;
	// tall gap between containers, left; a warm window low right
	c += vec3(3.4, 4.6, 4.8) * soft_box(d, normalize(vec3(-0.93, 0.10, 0.22)), normalize(vec3(0.22, 0.0, 0.93)), vec2(0.10, 0.75), r);
	c += vec3(5.0, 4.2, 2.4) * soft_box(d, normalize(vec3(0.86, 0.02, 0.45)), normalize(vec3(-0.45, 0.0, 0.86)), vec2(0.13, 0.10), r);
	return c;
}
float ggx(float nh, float a) {
	float a2 = a * a;
	float q = nh * nh * (a2 - 1.0) + 1.0;
	return a2 / (3.14159 * q * q);
}
// lamps and moving lights on a surface: diffuse in the first, shine in the second
void shine(vec3 p, vec3 n, vec3 v, float rough, float wrap, out vec3 dif, out vec3 spc) {
	dif = vec3(0.0);
	spc = vec3(0.0);
	for (int i = 0; i < LAMPS + ln; i++) {
		vec3 at = i < LAMPS ? LP[i] : lp[i - LAMPS].xyz;
		vec3 c = i < LAMPS ? LC[i] : lc[i - LAMPS];
		float size = i < LAMPS ? 0.12 : lp[i - LAMPS].w;
		vec3 l = at - p;
		float d2 = dot(l, l);
		float d = sqrt(d2);
		l /= d;
		float nl = dot(n, l);
		c /= d2 + size * size;
		dif += c * max((nl + wrap) / (1.0 + wrap), 0.0);
		float a = clamp(rough * rough + size / (d * 2.5), 0.003, 1.0);
		float g = ggx(max(dot(n, normalize(l + v)), 0.0), a) * (rough * rough + 0.003) / a;
		spc += c * min(g, 60.0) * max(nl, 0.0) * 0.25;
	}
}
uvec3 pcg(uvec3 v) {
	v = v * 1664525u + 1013904223u;
	v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
	v ^= v >> uvec3(16u);
	v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
	return v;
}
vec3 hash3(ivec3 c) { return vec3(pcg(uvec3(c + 1000)) >> uvec3(8u)) / 16777216.0; }
