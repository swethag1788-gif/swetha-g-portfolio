#version 300 es
precision highp float;

in vec2 v_uv;
out vec4 outColor;

uniform float u_time;
uniform vec2 u_resolution;
uniform float u_warp;      // 0.0 (idle) -> 1.0+ (scroll / card transition warp)
uniform float u_dark_mode; // 1.0 dark obsidian, 0.0 light editorial

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

void main() {
    vec2 uv = (v_uv - 0.5) * 2.0;
    uv.x *= u_resolution.x / max(u_resolution.y, 1.0);

    float r = length(uv);
    float angle = atan(uv.y, uv.x);

    float speed = 0.25 + u_warp * 1.9;
    float tunnel_z = 1.0 / max(r, 0.08) + u_time * speed;

    vec2 streak_uv = vec2(angle * 3.1831, tunnel_z * 2.2);
    vec2 grid = floor(streak_uv * vec2(22.0, 1.0));
    float h = hash(grid);
    float streak_pos = fract(tunnel_z * (1.2 + h * 1.6) + h * 10.0);
    float streak = smoothstep(0.92, 1.0, streak_pos) * smoothstep(0.08, 0.45, r);
    float star_mask = step(0.84, h);

    float ring_freq = 16.0 - u_warp * 4.0;
    float rings = sin(tunnel_z * ring_freq) * 0.5 + 0.5;
    rings = pow(rings, 8.0) * smoothstep(1.35, 0.15, r) * (0.28 + u_warp * 0.45);

    float rim_r = smoothstep(0.04, 0.0, abs(r - (0.42 + u_warp * 0.18) - 0.008));
    float rim_b = smoothstep(0.04, 0.0, abs(r - (0.42 + u_warp * 0.18) + 0.008));

    vec3 obsidian = vec3(0.039, 0.039, 0.047);
    vec3 indigo   = vec3(0.192, 0.180, 0.506);
    vec3 ice      = vec3(0.878, 0.906, 1.000);

    vec3 col = obsidian;
    col += indigo * rings * 0.55;
    col += ice * streak * star_mask * (0.22 + u_warp * 0.55);

    col.r += rim_r * 0.07 * (0.3 + u_warp);
    col.b += rim_b * 0.11 * (0.3 + u_warp);

    float vignette = smoothstep(0.0, 0.85, r);
    col = mix(obsidian * 0.9, col, vignette);

    if (u_dark_mode < 0.5) {
        vec3 paper = vec3(0.96, 0.96, 0.97);
        vec3 ink   = vec3(0.18, 0.19, 0.28);
        float light_signal = rings * 0.18 + streak * star_mask * 0.15;
        col = mix(paper, ink, clamp(light_signal, 0.0, 0.22));
    }

    outColor = vec4(col, 1.0);
}
