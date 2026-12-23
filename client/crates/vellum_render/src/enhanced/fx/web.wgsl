// Spider's web thrown over a permanent as it is returned to its owner's hand for a web-slinging
// cost (`Vfx::Web`, one shot over `progress` in `[0, 1]`). The web is at its full size within a
// tenth of its time under a puff of white, holds while the card flies away, and then its
// threads break up and fade (`VXnx3DA7NkQ` 30:01.53 to 30:02.47). Zero texture samples.
const VFX_WEB: u32 = 64u;
const BLOOM_GAIN_WEB: f32 = 0.22;

// The threads that run out from the middle.
const WEB_SPOKES: f32 = 11.0;
// The rings of thread between them, and the share of the web's radius from one to the next.
const WEB_RINGS: f32 = 4.0;
const WEB_RING_STEP: f32 = 0.165;

// Where spoke `i` lies, in spokes round from the left, and how far out it reaches.
fn web_spoke(i: f32, seed: f32) -> vec2<f32> {
    let n = (i + WEB_SPOKES) % WEB_SPOKES;
    let h = vfx_hash(vec2<f32>(n * 7.3 + 1.7, seed * 91.0 + 3.1));
    let g = vfx_hash(vec2<f32>(n * 3.9 + 5.3, seed * 47.0 + 9.7));
    return vec2<f32>(i + 0.62 * (h - 0.5), 0.66 + 0.3 * g);
}

fn shade_web(uv: vec2<f32>, t: f32, seed: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(2.0, 2.0 * aspect);
    let polar = vfx_polar(p);
    let r = polar.y;
    let u = (polar.x + 3.14159265) / 6.2831853 * WEB_SPOKES;

    // The two spokes on either side of this point.
    var i = floor(u);
    i = select(i, i - 1.0, u < web_spoke(i, seed).x);
    i = select(i, i + 1.0, u >= web_spoke(i + 1.0, seed).x);
    let before = web_spoke(i, seed);
    let after = web_spoke(i + 1.0, seed);
    let f = clamp((u - before.x) / max(after.x - before.x, 0.01), 0.0, 1.0);
    let near = select(after, before, f < 0.5);
    let nearest = select(i + 1.0, i, f < 0.5);

    // Spokes thicken toward their stuck ends.
    let reach = near.y;
    let aside = r * sin(min(abs(u - near.x) * 6.2831853 / WEB_SPOKES, 1.5));
    let thick = 0.009 + 0.016 * smoothstep(0.35, 1.0, r / reach);
    let spoke = (1.0 - smoothstep(thick, thick + 0.012, aside)) * (1.0 - smoothstep(reach - 0.09, reach, r));

    // Rings hang in toward the middle between two spokes, and a few of their threads are missing.
    let sag = 1.0 - 0.8 * f * (1.0 - f);
    let q = r / (sag * WEB_RING_STEP);
    let ring = clamp(round(q), 1.0, WEB_RINGS);
    let off = abs(q - ring) * WEB_RING_STEP * sag;
    let whole = step(0.12, vfx_hash(vec2<f32>(i * 5.1 + 2.3, ring * 9.7 + seed * 31.0)));
    let strand = (1.0 - smoothstep(0.009, 0.024, off)) * whole * step(r, min(before.y, after.y));
    let knot = 1.0 - smoothstep(0.02, 0.07, r);

    // It spreads from the middle, and later comes apart thread by thread.
    let spread = 1.1 * smoothstep(0.0, 0.1, t);
    let shown = 1.0 - smoothstep(spread - 0.12, spread, r);
    let wear = vfx_noise(p * 9.0 + vec2<f32>(seed * 23.0, nearest));
    let lasts = 1.0 - smoothstep(0.0, 0.5, smoothstep(0.66, 1.0, t) * 1.5 - wear);
    let web = max(max(spoke, strand * 0.85), knot) * shown * lasts * (1.0 - smoothstep(0.7, 1.0, t));

    // The puff of white that hides the card as the web lands, and pale shafts of light over it.
    let puff = smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.08, 0.3, t));
    let cloud = exp(-r * r * 6.0) * (0.45 + 0.75 * vfx_noise(p * 3.5 + vec2<f32>(seed * 11.0, t * 4.0))) * puff;
    let shafts = smoothstep(0.62, 0.95, vfx_noise(vec2<f32>(u * 1.6 + seed * 17.0, seed * 5.0)))
        * smoothstep(0.1, 0.4, r) * (1.0 - smoothstep(0.45, 0.95, r)) * (1.0 - smoothstep(0.12, 0.42, t)) * shown;

    let edge = vfx_quad_edge(uv, 0.88) * tint.a;
    let alpha = clamp(web * 0.95 + cloud * 0.7 + shafts * 0.22, 0.0, 1.0) * edge;
    return vec4<f32>(tint.rgb * alpha, alpha);
}
