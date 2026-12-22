// Stones break out of the table round an earthbent land (`Vfx::Earthbend`). Style 0 plays as
// earthbend resolves: a white flash on the land, then tall stones fanned behind its top edge and
// small ones at its lower corners, which stand and then sink. Style 1 follows the land into the
// creatures' row, where fewer stones break up into chips. `Z7v8MeRXmR0` 6:05.8 to 6:07.4. The land
// stays in view between the stones. Zero texture samples.

const VFX_EARTHBEND: u32 = 63u;
const BLOOM_GAIN_EARTHBEND: f32 = 0.30;

// One stone at `q` from its middle, with half-width `r` and its long side along `up`: how much of
// the pixel it covers, and how light the facet there is.
fn earthbend_stone(q: vec2<f32>, up: vec2<f32>, r: f32, h: f32) -> vec2<f32> {
    let side = vec2<f32>(-up.y, up.x);
    let a = vec2<f32>(dot(q, side), dot(q, up) * 0.58) / max(r, 1e-4);
    let slant = (h - 0.5) * 0.9;
    let walls = max(abs(a.x) * 0.98 + a.y * 0.24, -a.y);
    let peak = max(a.x * (0.62 + slant) + a.y * 0.78, a.y * 0.84 - a.x * (0.60 - slant));
    let d = max(walls, peak) - 0.82;
    let soft = max(0.006 / max(r, 1e-4), 0.03);
    let ridge = a.x - slant * 0.7 + a.y * 0.22;
    let facet = mix(0.95, 0.42, smoothstep(-0.05, 0.05, ridge));
    let rim = smoothstep(-0.16, -0.05, d) * 0.22;
    return vec2<f32>(1.0 - smoothstep(-soft, soft, d), facet + rim);
}

fn shade_earthbend(
    uv: vec2<f32>,
    t: f32,
    seed: f32,
    aspect: f32,
    tint: vec4<f32>,
    style: u32,
) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, max(aspect, 0.1));
    let settles = style == 1u;
    let edge = vfx_quad_edge(uv, 0.84);
    let count = select(9, 6, settles);
    // The stones stand from `sink.x` of the effect's time and are gone by `sink.y`.
    let sink = select(vec2<f32>(0.74, 0.98), vec2<f32>(0.42, 0.94), settles);

    var rock = 0.0;
    var light = 0.0;
    for (var i = 0; i < count; i++) {
        let n = f32(i);
        let h1 = vfx_hash(vec2<f32>(n * 1.71 + seed * 13.0, 4.3));
        let h2 = vfx_hash(vec2<f32>(n * 2.37 + seed * 7.0, 8.9));
        // The fan runs from the left corner over the top edge to the right corner.
        let along = n / f32(count - 1) * 2.0 - 1.0;
        let angle = along * 1.95 + (h1 - 0.5) * 0.16;
        let out = vec2<f32>(sin(angle), -cos(angle));
        let tall = mix(0.040, 0.066, 1.0 - abs(along)) * mix(0.85, 1.2, h2);
        let rise = smoothstep(0.02 + h1 * 0.05, 0.14 + h1 * 0.05, t);
        let fall = smoothstep(sink.x + h2 * 0.08, sink.y, t);
        let reach = mix(0.45, 1.0, rise);
        let at = out * vec2<f32>(0.245, 0.225) * reach + vec2<f32>(0.0, fall * 0.05);
        let r = tall * rise * (1.0 - fall);
        let up = normalize(out + vec2<f32>(0.0, -0.9));
        let stone = earthbend_stone(p - at, up, r, h2);
        light = mix(light, stone.y * mix(0.8, 1.1, h1), stone.x);
        rock = max(rock, stone.x);
    }

    // Chips fly outward as the stones break the table, and again as they crumble.
    var chips = 0.0;
    let start = select(0.02, sink.x, settles);
    let age = clamp((t - start) / 0.42, 0.0, 1.0);
    for (var i = 0; i < 7; i++) {
        let n = f32(i);
        let h = vfx_hash(vec2<f32>(n * 3.13 + seed * 17.0, 2.1));
        let a = n * 0.8976 + h;
        let at = vec2<f32>(cos(a), sin(a) - 0.35) * mix(0.16, 0.42, age) * mix(0.7, 1.1, h)
            + vec2<f32>(0.0, age * age * 0.10);
        let q = abs(p - at);
        chips = max(chips, 1.0 - smoothstep(0.006, 0.011, q.x + q.y * 0.7));
    }
    chips *= smoothstep(0.0, 0.05, age) * (1.0 - smoothstep(0.6, 1.0, age));

    // Dust hangs low behind the stones.
    let dist = length(p * vec2<f32>(1.0, 1.15));
    let band = exp(-pow(dist - 0.25, 2.0) / (2.0 * 0.075 * 0.075));
    let cloud = smoothstep(0.22, 0.72, vfx_fbm(p * 7.0 + vec2<f32>(seed * 5.0, t * 0.9)));
    let dust = band * cloud * smoothstep(0.03, 0.16, t) * (1.0 - smoothstep(sink.x, 1.0, t));

    // Only the first break begins with a flash, and it leaves the land glowing for a moment.
    let flash = select(1.0 - smoothstep(0.06, 0.34, t), 0.0, settles);
    let glare = exp(-dot(p, p) / (2.0 * 0.085 * 0.085))
        + 0.6 * exp(-(p.x * p.x) / (2.0 * 0.22 * 0.22) - (p.y * p.y) / (2.0 * 0.012 * 0.012));

    let solid = max(rock, chips);
    let stone_rgb = tint.rgb * mix(0.55, max(light, 0.0), rock);
    let alpha = clamp(solid + (1.0 - solid) * dust * 0.55, 0.0, 1.0) * edge * tint.a;
    let body = mix(tint.rgb * 0.16, stone_rgb, solid) * alpha;
    let hot = vec3<f32>(1.0, 0.95, 0.84) * glare * flash * smoothstep(0.0, 0.03, t);
    return vec4<f32>(body + hot * edge * tint.a, alpha);
}
