shader_type spatial;
render_mode unshaded, cull_disabled, blend_mix, depth_draw_never, depth_test_disabled;
#include "common.gdshaderinc"
// Loose liquid over the picture: skin, refraction, glints. And the push of a big blow through wet air.
uniform sampler2D field : filter_linear, repeat_disable;
uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform vec3 hue[4];
uniform vec4 shock = vec4(0.0);   // place on the screen, radius (of the height), strength
uniform vec2 px;
varying mat3 view;
void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
	view = mat3(INV_VIEW_MATRIX);
}
float sum(vec2 u) { return dot(texture(field, u).rgb, vec3(1.0)); }
void fragment() {
	vec3 f = texture(field, SCREEN_UV).rgb;
	float t = f.r + f.g + f.b;
	float aspect = px.x / px.y;
	vec2 s = (SCREEN_UV - shock.xy) * vec2(aspect, 1.0);
	float r = length(s);
	float push = shock.w * exp(-sq((r - shock.z) / 0.035)) * step(0.001, shock.w);
	float skin = smoothstep(0.30, 0.36, t);
	if (skin < 0.002 && push < 0.01 && t < 0.02) { discard; }
	vec2 e = vec2(2.2 / px.x, 2.2 / px.y);
	vec2 g = vec2(sum(SCREEN_UV + vec2(e.x, 0.0)) - sum(SCREEN_UV - vec2(e.x, 0.0)), sum(SCREEN_UV - vec2(0.0, e.y)) - sum(SCREEN_UV + vec2(0.0, e.y)));
	float thick = 1.0 - exp(-max(t - 0.3, 0.0) * 0.55);
	// currents in it: long folds that bend what is behind and catch the lamps
	vec2 sp = SCREEN_UV * vec2(aspect, 1.0);
	vec4 w1 = texture(noise, vec3(sp * 2.6 - g * 0.10, now * 0.35));
	vec4 w2 = texture(noise, vec3(sp * 6.5 + w1.xy * 0.8, now * 0.6));
	vec2 fold = (w1.xy - 0.5) * 1.5 + (w2.xy - 0.5) * 0.9;
	vec3 n = normalize(vec3(-g * 1.5 * (1.0 - thick * 0.6) + fold * 0.75, 0.62));
	vec3 q = f / max(t, 0.001);
	float ink = smoothstep(0.34, 0.74, w1.z * 0.55 + w2.z * 0.45);
	vec3 hu = q.r * mix(hue[0], hue[1], ink) + q.g * mix(hue[2], hue[3], ink) + q.b * vec3(1.0, 0.98, 0.80);
	vec2 bent = SCREEN_UV - n.xy * vec2(1.0, -1.0) * 0.022 * skin + normalize(s + 1e-5) * vec2(1.0 / aspect, 1.0) * push * 0.018;
	vec3 back = texture(screen, bent).rgb;
	vec3 wn = normalize(view * n);
	vec3 V = normalize(view * vec3(0.0, 0.0, 1.0));
	vec3 rf = reflect(-V, wn);
	float fr = 0.03 + 0.97 * pow(clamp(1.0 - n.z, 0.0, 1.0), 4.0);
	float core = smoothstep(0.60, 1.0, thick);
	vec3 c = back * mix(vec3(0.75), hu * 1.3 + 0.1, 0.75) * (1.0 - thick) + neon(hu, (0.10 + (1.55 + 0.7 * q.b) * thick) * (0.45 + 1.1 * smoothstep(0.3, 0.7, w2.x)) + 1.1 * core * core);
	c += neon(hu, 0.9) * smoothstep(0.50, 0.33, t) * 0.55;
	c += env(rf, 0.05) * (fr + 0.05) * 1.2;
	ALBEDO = mix(back * (1.0 + push * 0.12), c, skin);
	ALPHA = max(skin, clamp(push * 2.0, 0.0, 1.0));
	ALBEDO = dot(ALBEDO, vec3(1.0)) < 200.0 ? max(ALBEDO, vec3(0.0)) : hu;
	// a little of it hangs as vapour
	if (skin < 0.5 && push < 0.01) { ALBEDO = mix(hu * 0.8, ALBEDO, skin); ALPHA = max(skin, min(t * 0.35, 0.10)); }
}
