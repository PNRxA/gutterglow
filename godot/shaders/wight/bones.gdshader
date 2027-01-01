shader_type spatial;
render_mode unshaded, cull_back, blend_mix, depth_draw_always, shadows_disabled;
// The skeleton, drawn as if the skin before it were not there.
uniform vec3 tint;
uniform vec3 tint3;
uniform float size = 1.0;
uniform float broad = 0.2;
uniform float shown = 0.0;
uniform float hurt = 0.0;
uniform float wight = 0.0;
uniform float time = 0.0;
uniform float shape_only = 0.0;
varying float deep;
varying vec2 kind;

void vertex() {
	kind = UV;
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	vec4 mid = MODELVIEW_MATRIX * vec4(0.0, 1.0, 0.0, 1.0);
	deep = v.z - mid.z;
	float push = mix(broad, broad * 0.45, step(0.75, UV.x)) * 1.3 + 0.05;
	vec4 p = PROJECTION_MATRIX * v;
	vec4 q = PROJECTION_MATRIX * (v + vec4(0.0, 0.0, push, 0.0));
	POSITION = vec4(p.xy, q.z / q.w * p.w, p.w);
}

void fragment() {
	float face = clamp(abs(dot(normalize(NORMAL), VIEW)), 0.0, 1.0);   // beyond 1 by a hair, pow gives NaN and the glow a white disc
	vec3 h = mix(tint, tint3, wight);
	float beat = pow(0.5 + 0.5 * sin(time * 9.0 - kind.y * 3.0), 4.0);
	float nearer = smoothstep(-broad * 1.2, broad * 0.7, deep);
	float trunk = 1.0 - smoothstep(0.3, 0.9, kind.x);
	vec3 c = h * (0.35 + 1.1 * face) + mix(h, vec3(1.0, 0.96, 0.88), 0.65) * smoothstep(0.55, 1.0, face) * (1.0 + 0.6 * beat);
	c *= mix(0.22, 1.0, max(nearer, 1.0 - trunk));
	c *= mix(1.0, 0.62, (1.0 - trunk) * wight);
	ALBEDO = mix(c, vec3(0.002), shape_only);
	ALPHA = shape_only > 0.5 ? 1.0 : clamp(shown * 1.3, 0.0, 1.0) * mix(1.0, 0.75, (1.0 - trunk) * wight);
}
