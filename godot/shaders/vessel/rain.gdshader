shader_type spatial;
render_mode unshaded, cull_disabled, blend_add, depth_draw_never;
#include "common.gdshaderinc"
// Every quad is one drop: COLOR = seeds, UV its corners. It falls in the shader; in slow motion the streaks become drops.
uniform vec3 mid;
uniform float speed = 1.0;
uniform vec4 gust = vec4(0.0);   // place and strength of a blow that pushes the rain away
varying vec3 wp;
varying float bright;
void vertex() {
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 box = vec3(26.0, 14.0, 13.0);
	vec3 v = vec3(-1.7, -13.0 - 4.0 * COLOR.a, 0.0);
	vec3 p = COLOR.rgb * box + v * now;
	vec3 o = mid + vec3(0.0, 1.0, -2.5) - box * 0.5;
	p = mod(p - o, box) + o;
	vec3 g = p - gust.xyz;
	float d = length(g);
	p += normalize(g) * gust.w * exp(-d * 0.35);
	float len = 0.012 + 0.26 * speed;
	vec3 dir = normalize(v);
	vec3 side = normalize(cross(dir, cam - p));
	float w = mix(0.0085, 0.0045, clamp(speed, 0.0, 1.0)) * (0.7 + 0.6 * COLOR.a);
	// never thinner than a pixel, only fainter
	float px = length(cam - p) * 0.46 / VIEWPORT_SIZE.y;
	bright = min(w / (px * 0.55), 1.0);
	w = max(w, px * 0.55);
	p += dir * (UV.y - 0.5) * max(len, w * 2.0) + side * (UV.x - 0.5) * 2.0 * w;
	if (p.y < 0.0 && abs(p.x) < 8.0 && p.z > -4.2 && p.z < 1.7) { bright = 0.0; }
	if (length(cam - p) < 4.0) { bright = 0.0; }
	wp = p;
	VERTEX = p;
}
void fragment() {
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 c = vec3(0.085, 0.108, 0.108) + min(airlight(cam, wp), vec3(0.4)) * 0.8;
	for (int i = 0; i < ln; i++) {
		vec3 q = lp[i].xyz - wp;
		c += lc[i] * 0.085 / (0.25 + dot(q, q));
	}
	vec2 u = UV * 2.0 - 1.0;
	ALBEDO = c;
	ALPHA = clamp((1.0 - u.x * u.x) * (1.0 - u.y * u.y) * bright * mix(1.0, 0.42, clamp(speed, 0.0, 1.0)), 0.0, 1.0);
}
