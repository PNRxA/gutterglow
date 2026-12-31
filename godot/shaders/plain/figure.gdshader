shader_type spatial;
render_mode unshaded, cull_back;

uniform vec3 tint;
uniform vec3 tint2;
// 0: light rises from the feet; 1: it spreads from the chest
uniform float by_heart = 0.0;
uniform float fill = 0.0;
uniform float gulp = 0.0;
uniform float hurt = 0.0;
uniform float charge = 0.0;
uniform float eye = 1.0;

varying flat float part;
varying float height;
varying float heart;

void vertex() {
	part = CUSTOM0.x;
	heart = CUSTOM1.z;
	height = mix(CUSTOM0.y, heart, by_heart);
}

void fragment() {
	float rim = pow(1.0 - abs(dot(normalize(NORMAL), VIEW)), 3.5);
	float up = dot((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz, vec3(0.0, 1.0, 0.0));
	vec3 c = vec3(0.006) + tint * rim * 0.55;
	float level = fill * 1.02;
	float inside = 1.0 - smoothstep(level - 0.012, level + 0.004, height);
	float line = exp(-abs(height - level) * 60.0) * step(0.02, fill);
	vec3 hue = mix(tint, tint2, by_heart * smoothstep(0.25, 0.9, heart));
	c += hue * inside * (0.42 + 0.22 * up + 0.4 * gulp + 0.5 * charge);
	c += tint * line * 0.5;
	if (part > 5.5 && part < 6.5) {
		c = mix(tint * 0.15, tint + 0.35, eye);
	} else if (part > 6.5 && part < 7.5) {
		c = tint + 0.1;
	}
	ALBEDO = mix(c, vec3(1.0), smoothstep(0.55, 1.0, hurt) * 0.8);
}
