shader_type spatial;
render_mode unshaded, cull_back;
#include "common.gdshaderinc"

// Fighters: vessels of cracked black glass with light in them as a liquid.
uniform vec3 tint;
uniform vec3 tint2;
uniform float fill = 0.0;
uniform float gulp = 0.0;
uniform float hurt = 0.0;
uniform float charge = 0.0;
uniform float eye = 1.0;
uniform float over = 0.0;    // 0..1, pressure beyond the brim
uniform float damage = 0.2;  // how many of the cracks are open
// the liquid's surface in the world: height, slope along x, middle x, wave height
uniform vec4 surface = vec4(-9.0, 0.0, 0.0, 0.0);
uniform vec3 root;
uniform float lifted = 0.0;  // share of plates that have come off
// blows: place in the rest pose, w = size of the web
uniform vec4 web[4];
uniform vec3 webn[4];

varying flat float part;
varying vec3 rest;
varying vec3 wp;
varying vec3 wn;
varying vec4 c1;
varying float rad;
varying float along;

const float PLATE = 5.6;     // plates a metre; shards.rs knows the same number

float level(vec3 p) {
	float x = p.x - surface.z;
	float w = sin(x * 10.0 + now * 9.0) + 0.5 * sin(x * 19.0 - now * 13.0 + p.z * 9.0) + 0.35 * sin(p.z * 14.0 + now * 7.0);
	return surface.x + clamp(surface.y * x, -0.5, 0.5) + surface.w * w;
}

void vertex() {
	part = CUSTOM0.x;
	rad = CUSTOM0.w;
	along = CUSTOM0.y;
	c1 = CUSTOM1;
	rest = CUSTOM2.xyz;
	// pressure bulges the plates
	if (part < 2.5) {
		float b = sin(now * 26.0 + rest.y * 9.0 + rest.z * 5.0) * 0.5 + 0.5;
		VERTEX += NORMAL * over * (0.006 + 0.012 * b) * smoothstep(0.02, 0.08, rad);
	}
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}

// plate: id's random numbers, distance to its border (m), place in it; pair: random of this border
vec3 plates(vec3 p, out float edge, out float pair, out vec3 from) {
	vec3 q = p * PLATE;
	ivec3 c = ivec3(floor(q));
	vec3 f = q - vec3(c);
	float d1 = 9.0, d2 = 9.0;
	vec3 a = vec3(0.0), b = vec3(0.0), ha = vec3(0.0), hb = vec3(0.0);
	for (int i = 0; i < 27; i++) {
		ivec3 o = ivec3(i % 3, (i / 3) % 3, i / 9) - 1;
		vec3 h = hash3(c + o);
		vec3 r = vec3(o) + h - f;
		float d = dot(r, r);
		if (d < d1) { d2 = d1; b = a; hb = ha; d1 = d; a = r; ha = h; }
		else if (d < d2) { d2 = d; b = r; hb = h; }
	}
	edge = dot(0.5 * (a + b), normalize(b - a)) / PLATE;
	pair = fract((ha.x + hb.x) * 7.31 + (ha.y + hb.y) * 3.17);
	from = -a / PLATE;
	return ha;
}

void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	if (cam.y < 0.0 && wp.y < 0.0) { discard; }
	vec3 V = normalize(cam - wp);
	vec3 N = normalize(wn);
	if (dot(N, V) < 0.0) { N = normalize(N - V * dot(N, V) * 1.05); }
	bool glass = part < 2.5;
	bool cloth = part > 2.5 && part < 3.5;
	vec4 n1 = texture(noise, rest * 1.1);
	vec4 n2 = texture(noise, rest * 4.3 + 0.37);
	vec4 n3 = texture(noise, rest * 15.0);

	// ---- plates and cracks, stuck to the body
	float edge = 1.0, pair = 1.0;
	vec3 from = vec3(0.0);
	vec3 id = vec3(0.5);
	float crack = 0.0, seam = 0.0;
	vec3 pn = N;
	if (glass) {
		vec3 warp = (n1.xyz - 0.5) * 0.16 + (n2.xyz - 0.5) * 0.085 + (n3.xyz - 0.5) * 0.014;
		id = plates(rest + warp, edge, pair, from);
		float open = smoothstep(damage + 0.12, damage - 0.12, pair);
		float wide = (0.0011 + 0.0045 * open * n2.w) * (1.0 + over * 1.6 + hurt);
		float px = length(fwidth(rest)) * 0.7;
		crack = smoothstep(wide + px, wide * 0.3, edge) * open * clamp(wide / px * 1.6, 0.35, 1.0);
		// no crack is equally wide all along
		float vary = smoothstep(0.30, 0.62, n1.w * 0.5 + n2.w * 0.5);
		crack *= 0.12 + 1.1 * vary;
		seam = exp(-edge / 0.016) * open * (0.25 + 0.85 * vary);
		// webs where blows have landed: rays and broken rings
		for (int i = 0; i < 4; i++) {
			if (web[i].w <= 0.0) { continue; }
			vec3 d = rest + warp * 0.8 - web[i].xyz;
			float r = length(d);
			if (r > web[i].w) { continue; }
			vec3 t = normalize(cross(webn[i], vec3(0.31, 0.9, 0.2)));
			float a = atan(dot(d, cross(webn[i], t)), dot(d, t)) / 6.2832 * 13.0 + float(i) * 0.37;
			float s = floor(a);
			float jit = fract(sin(s * 91.7 + float(i) * 13.0) * 4375.5);
			float ray = abs(fract(a) - 0.5 + (jit - 0.5) * 0.5) * r * 6.2832 / 13.0;
			float ring = abs(fract(r * 15.0 + jit * 1.7) - 0.5) / 15.0;
			float far = web[i].w * (0.45 + 0.55 * jit);
			float w = max(smoothstep(0.003 + px, 0.0, ray), smoothstep(0.0022 + px, 0.0, ring) * step(0.35, jit) * step(r, far * 0.7));
			w *= smoothstep(far, far * 0.6, r);
			crack = max(crack, w);
			seam = max(seam, exp(-min(ray, ring * 1.5) / 0.014) * smoothstep(far, far * 0.5, r));
			seam = max(seam, exp(-r / 0.03));
		}
		// knapped: every plate leans its own way and carries ripples from where it was struck
		float rip = length(from - (id - 0.5) * 0.12);
		vec3 lean = (id - 0.5) * 0.62 + normalize(from + 1e-4) * sin(rip * 240.0) * 0.045 * smoothstep(0.02, 0.07, rip);
		pn = normalize(N + lean * (0.75 + damage * 0.5) + (n2.xyz - 0.5) * 0.16);
		// chipped along the seams
		pn = normalize(pn + (n3.xyz - 0.5) * 1.6 * exp(-edge / 0.007));
	} else if (cloth) {
		pn = normalize(N + (n2.xyz - 0.5) * 0.7 + (n3.xyz - 0.5) * 0.5);
	} else {
		pn = normalize(N + (n2.xyz - 0.5) * 0.35 + (n3.xyz - 0.5) * 0.35);
	}
	if (dot(pn, V) < 0.04) { pn = normalize(pn + V * (0.04 - dot(pn, V))); }

	// ---- dirt, fingers, water
	float dirt = smoothstep(0.46, 0.72, n1.x * 0.55 + n2.y * 0.45 + (1.0 - c1.x) * 0.5);
	float smear = smoothstep(0.5, 0.66, n1.z) * 0.22;
	vec3 fc = rest * 9.0;
	vec3 fh = hash3(ivec3(floor(fc)) + 77);
	vec3 fd = fract(fc) - 0.5 - (fh - 0.5) * 0.3;
	float fr = length(fd * vec3(1.0, 0.72, 1.0));
	smear += step(0.62, fh.x) * smoothstep(0.26, 0.2, fr) * (0.10 + 0.16 * smoothstep(-0.3, 0.6, sin(fr * 170.0 + n2.x * 9.0)));
	float rough = glass ? 0.045 + dirt * 0.55 + smear + seam * 0.10 : cloth ? 0.52 : 0.30 + 0.4 * n2.y + dirt * 0.2;
	// beads and running water
	vec3 bc = rest * 34.0;
	ivec3 bi = ivec3(floor(bc));
	vec3 bh = hash3(bi + 311);
	vec3 bd = fract(bc) - 0.5 - (bh - 0.5) * 0.45;
	float br = 0.10 + 0.22 * bh.y;
	float bead = step(0.60, bh.z) * smoothstep(br, br * 0.75, length(bd));
	float run = texture(noise, vec3(rest.x * 7.0, rest.y * 0.7 + now * 0.16, rest.z * 7.0)).y;
	run = smoothstep(0.60, 0.66, run) * smoothstep(-0.7, 0.2, N.y + 0.5);
	pn = normalize(pn + (MODEL_MATRIX * vec4(bd / br, 0.0)).xyz * bead * 0.55 * step(length(bd), br));
	rough = mix(rough, 0.05, max(bead, run * 0.85));
	dirt *= 1.0 - run;

	// ---- the vessel's inside
	float ndv = clamp(dot(N, V), 0.0, 1.0);
	float S = level(wp);
	float r0 = glass ? clamp(rad, 0.012, 0.34) : 0.02;
	vec3 D = normalize(refract(-V, normalize(mix(N, pn, 0.35)), 0.74));
	float chord = 2.0 * r0 * max(dot(-D, N), 0.12);
	vec3 lit = vec3(0.0);
	float en = 0.0;      // strength of the light inside
	vec3 hu = tint;
	float full = clamp(fill, 0.0, 1.0);
	float heat = 0.25 + 0.75 * smoothstep(0.75, 1.0, fill) + over * 0.35 + gulp * 0.35 + charge * 0.25;
	float power = 1.0 + gulp * 0.5 + hurt * 1.0 + over * 0.10 + charge * 0.15;
	float wet_part = 0.0;
	float line = 0.0;
	float under = smoothstep(-0.004, 0.004, S - wp.y) * step(0.01, fill);
	if (glass && fill > 0.01) {
		float sum = 0.0;
		float through = 1.0;
		vec3 hs = vec3(0.0);
		float hw = 0.0001;
		float jit = fract(52.98 * fract(dot(FRAGCOORD.xy, vec2(0.0671, 0.00584))));
		for (int i = 0; i < 7; i++) {
			float u = (float(i) + jit) / 7.0;
			vec3 q = wp + D * chord * u;
			float in_l = smoothstep(-0.006, 0.006, level(q) - q.y);
			if (in_l <= 0.0) { continue; }
			vec3 l = q - root;
			vec4 k = texture(noise, l * 0.95 + vec3(0.0, -now * 0.11, now * 0.05));
			vec4 k2 = texture(noise, l * 2.6 + (k.xyz - 0.5) * 0.9 + vec3(now * 0.07, -now * 0.23, 0.0));
			float ink = smoothstep(0.43, 0.60, k.x * 0.5 + k2.y * 0.5);
			float wisps = 0.45 + 1.1 * smoothstep(0.35, 0.68, k2.z);
			float m = (u - 0.5) * 2.0 * max(ndv, 0.12);
			float core = clamp(1.0 - sqrt(m * m + (1.0 - ndv * ndv)), 0.0, 1.0);
			float c = (0.14 + 1.7 * core) * wisps + pow(core, 2.5) * 5.0 * heat;
			c *= through * in_l;
			en += c;
			hs += mix(tint, tint2, ink * 0.8) * c;
			hw += c;
			through *= 1.0 - in_l * 0.20;
			sum += in_l;
		}
		en *= 0.36;
		hu = mix(tint, hs / hw, min(hw * 4.0, 1.0));
		wet_part = sum / 7.0;
		// bubbles
		vec3 bp = (wp + D * chord * 0.3 - root) * 19.0;
		bp.y -= now * 7.0;
		bp.xz += sin(bp.yy * 0.9 + vec2(0.0, 1.7)) * 0.22;
		vec3 bb = hash3(ivec3(floor(bp)) + 911);
		vec3 be = fract(bp) - 0.5 - (bb - 0.5) * 0.5;
		float bz = 0.07 + 0.16 * bb.y;
		float bl = length(be.xy) / bz;
		float bub = step(0.70 - gulp * 0.3 - over * 0.2, bb.z) * (smoothstep(1.0, 0.86, bl) * smoothstep(0.55, 0.95, bl) + 0.8 * smoothstep(0.35, 0.1, length(be.xy / bz - vec2(-0.3, 0.35))));
		en += bub * wet_part * 0.9;
		// the surface: bright where it meets the glass, in front and behind
		vec3 bk = wp + D * chord;
		float near = exp(-abs(wp.y - S) / 0.0065);
		float back = exp(-abs(bk.y - level(bk)) / 0.010);
		float film = smoothstep(0.0, 0.01, wp.y - S) * smoothstep(0.0, 0.01, level(bk) - bk.y);
		line = (near * (0.5 + 0.9 * n2.x) + 0.35 * exp(-abs(wp.y - S - 0.006) / 0.018)) * (fill < 0.995 ? 1.0 : 0.0);
		en += (near * 1.0 + back * 1.0 + film * 0.6) * (fill < 0.995 ? 1.0 : 0.0);
		// light creeps up inside the empty glass
		en += exp(-max(wp.y - S, 0.0) / 0.09) * (1.0 - under) * 0.28;
		en *= power;
	}
	// what lies in the glass itself: smoky bands, plates of other thickness, thick walls at the rim
	float band = texture(noise, vec3(rest.x * 1.7, rest.y * 5.0, rest.z * 1.7) + n1.xyz * 0.8).x;
	float smoke = smoothstep(0.38, 0.62, band);
	float clear = mix(0.16, 1.0, id.z * 0.5 + 0.5 * smoke) * smoothstep(0.10, 0.80, ndv);
	clear = mix(clear, 1.0, 0.25 * smoothstep(0.8, 1.1, fill));
	// under pressure plates darken against the glare in the gaps between them
	clear *= mix(0.20, 1.0, smoothstep(0.12, 0.55, fract(id.y * 3.7 + id.x)));
	clear *= 1.0 - dirt * 0.65;
	clear *= mix(1.0, 0.5, seam * (1.0 - crack));
	float gone = 0.0;
	if (glass && lifted > 0.0) { gone = step(id.x, lifted) * step(0.045, rad) * smoothstep(0.0, 0.006, edge); }
	clear = mix(clear, 1.5, gone);

	// ---- outside
	float cosv = clamp(dot(pn, V), 0.0, 1.0);
	vec3 dif, spc;
	shine(wp, pn, V, rough, cloth ? 0.4 : 0.0, dif, spc);
	float ao = mix(0.35, 1.0, c1.x);
	vec3 base = vec3(0.0);
	vec3 f0 = vec3(0.05);
	if (glass) {
		base = mix(vec3(0.0025, 0.003, 0.0035), vec3(0.030, 0.027, 0.021), dirt);
	} else if (cloth) {
		base = mix(vec3(0.010, 0.011, 0.012), vec3(0.030, 0.027, 0.024), n2.x);
		f0 = vec3(0.035);
	} else {
		float rust = smoothstep(0.42, 0.60, n1.y * 0.5 + n2.x * 0.5);
		base = mix(vec3(0.030, 0.032, 0.034), vec3(0.055, 0.026, 0.012), rust);
		f0 = mix(vec3(0.33, 0.34, 0.34), vec3(0.06, 0.045, 0.035), rust);
		rough = mix(rough, 0.75, rust * (1.0 - run));
	}
	vec3 F = f0 + (1.0 - f0) * pow(max(1.0 - cosv, 0.0), 5.0) * (1.0 - rough * 0.8);
	vec3 R = reflect(-V, pn);
	vec3 sky = env(R, rough);
	// light from the own floor and from behind makes the edge of the figure
	float rim = pow(max(1.0 - ndv, 0.0), 3.0) * smoothstep(-0.5, 0.6, N.y + 0.25 * N.x);
	vec3 c = base * (dif + 0.05) * ao + F * sky * ao * (1.0 - 0.88 * dirt) + spc * mix(F * 1.6, vec3(0.5), 0.06);
	c += vec3(0.42, 0.54, 0.54) * (0.35 + 1.1 * smoothstep(0.0, 0.8, N.x * 0.8 + N.y * 0.5)) * rim * (0.35 + 0.65 * n2.w) * (1.0 - 0.5 * rough);
	c += tint * pow(max(1.0 - ndv, 0.0), 2.6) * 0.16;
	if (glass) {
		// broken edges catch what light there is
		c += (0.03 + 0.4 * sky) * seam * exp(-edge / 0.004) * 0.35;
		c = mix(c, vec3(0.002), crack * 0.6);
		lit = neon(hu, en * clear) + neon(tint, line * 2.1) * smoothstep(0.0, 0.3, ndv);
		c = c * (1.0 - gone) + lit;
		float near_l = under + (1.0 - under) * exp(-max(wp.y - S, 0.0) / 0.09);
		float ember = 0.10 * exp(-c1.z * 5.0) + 0.02;   // a rest of light, always, near the heart
		float g = max(near_l * step(0.01, fill), ember) + hurt * 0.7;
		c += neon(tint, crack * g * (2.0 + 1.6 * smoothstep(0.7, 1.0, fill) * under + 0.8 * over + 1.5 * hurt));
		c += tint * seam * g * 0.35;
	} else {
		// iron and cloth take it up later, from the heart outwards
		float way = part > 3.5 && part < 4.5 ? c1.z - 0.25 : c1.z;
		float soak = smoothstep(way - 0.10, way + 0.05, fill * 1.12);
		if (cloth) {
			float vein = smoothstep(0.10, 0.02, abs(n2.z - 0.5)) * 0.8 + 0.35;
			c += neon(mix(tint, tint2, smoothstep(0.2, 1.0, c1.w)), soak * vein * (0.40 + 0.5 * c1.w) * power);
		} else {
			float pits = smoothstep(0.055, 0.015, abs(n1.z + 0.35 * n2.x - 0.66) * 3.2) + 0.9 * smoothstep(0.75, 0.35, c1.x);
			c += neon(tint, pits * soak * (0.9 + over * 1.8) * power);
			c += tint * soak * (0.05 + 0.30 * over * over) * (0.5 + n1.x);
		}
	}
	if (part > 5.5 && part < 6.5) { c = mix(tint * 0.2, (tint + 0.35) * 1.9, eye); }
	else if (part > 6.5 && part < 7.5) { c = (tint * 1.7 + 0.12) * (0.75 + 0.5 * n2.x) * (1.0 + full * 0.8); }
	ALBEDO = haze(c, cam, wp);
}
