// Procedural Enhanced-tier fire for firebending (Arena, recording `Z7v8MeRXmR0` at 9:27.0).
//
// `Vfx::FireBurst`, at the mana pool as the fire lands: a white-hot flash in a red glow, two
// flames that curl round the middle, and embers thrown outward.
//
// `Vfx::FireRing`, round the ability as it resolves: flames that flare outward from the
// plate's edges, thin to a burning rim and go out. The plate's face stays legible.
//
// Zero texture samples; smooth quad-edge feathering.

const VFX_FIRE_BURST: u32 = 61u;
const VFX_FIRE_RING: u32 = 62u;
const BLOOM_GAIN_FIRE: f32 = 0.22;

// Fire's color at `heat`, from a red edge through `tint` to a pale yellow middle.
fn fire_color(tint: vec3<f32>, heat: f32) -> vec3<f32> {
    let edge = tint * vec3<f32>(0.85, 0.30, 0.15);
    let body = mix(edge, tint, smoothstep(0.10, 0.50, heat));
    return mix(body, vec3<f32>(1.0, 0.90, 0.50), smoothstep(0.50, 1.0, heat));
}

fn shade_fire_burst(
    uv: vec2<f32>,
    t: f32,
    seed: f32,
    aspect: f32,
    tint: vec4<f32>,
) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, max(aspect, 0.1));
    let dist = length(p);
    let edge = vfx_quad_edge(uv, 0.75);

    // 1. The flash, and the red glow it leaves.
    let core = exp(-(dist * dist) / 0.010) * (1.0 - smoothstep(0.05, 0.45, t));
    let glow = exp(-(dist * dist) / 0.040) * (1.0 - smoothstep(0.15, 0.80, t));

    // 2. Two flames that curl round the middle and are eaten away.
    let turn = atan2(p.y, p.x) + t * 5.0 + seed * 6.283;
    let n = vfx_fbm(p * 11.0 + vec2<f32>(seed * 7.0, t * 2.5));
    let radius = mix(0.09, 0.19, sqrt(t)) + (n - 0.5) * 0.07;
    let band = 1.0 - smoothstep(0.0, 0.035, abs(dist - radius));
    let arms = smoothstep(-0.1, 0.8, sin(turn * 2.0 + n * 3.0)) * smoothstep(0.04, 0.22, t);
    let curl = band * arms * smoothstep(t * 0.75, t * 0.75 + 0.22, n + 0.12);

    // 3. Embers, seen once they have left the flash.
    let embers = bolt_sparks(p, t, seed, 16u, 0.36, 0.008) * smoothstep(0.05, 0.13, dist);

    let heat = clamp(core + curl * (1.0 - t * 0.7), 0.0, 1.0);
    let flame = clamp(core + curl, 0.0, 1.0) * edge * tint.a;
    let light = (fire_color(tint.rgb, 0.05) * glow * 0.7 + fire_color(tint.rgb, 0.6) * embers)
        * edge * tint.a;
    return vec4<f32>(fire_color(tint.rgb, heat) * flame + light, flame * 0.75);
}

fn shade_fire_ring(
    uv: vec2<f32>,
    t: f32,
    seed: f32,
    aspect: f32,
    tint: vec4<f32>,
) -> vec4<f32> {
    let tall = max(aspect, 0.1);
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, tall);
    let edge = vfx_quad_edge(uv, 0.72);

    // The distance from the plate's rounded edge, negative inside it.
    let corner = 0.03;
    let q = abs(p) - vec2<f32>(0.25, 0.25 * tall) + vec2<f32>(corner);
    let box = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - corner;

    // Flames run outward from the middle, longest just after they catch.
    let flow = p * (9.0 / (1.0 + t * 1.4));
    let n = vfx_fbm(flow + vec2<f32>(seed * 9.0, seed * 5.0));
    // As the plate leaves, the flames come loose from its edge and break into separate licks.
    let loose = smoothstep(0.28, 0.50, t);
    let d = box + loose * (vfx_noise(p * 13.0 + vec2<f32>(seed * 3.0, t * 4.0)) - 0.35) * 0.16;
    let flare = smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.18, 0.75, t));
    let reach = mix(0.07, 0.24, flare) * smoothstep(0.25, 0.75, n);
    let outer = (1.0 - smoothstep(reach * 0.45, reach + 0.008, d)) * smoothstep(-0.001 - loose * 0.03, 0.0, d);
    // Inside, only a thin rim burns, and it is out before the plate leaves, so that no empty
    // outline stands in its place.
    let inner = exp(d * 38.0) * step(d, 0.0) * smoothstep(0.2, 0.6, n)
        * (1.0 - smoothstep(0.22, 0.38, t));
    let life = smoothstep(0.0, 0.05, t) * smoothstep(t * 1.05 - 0.25, t * 1.05, n + 0.08)
        * (1.0 - smoothstep(0.80, 1.0, t));
    let flame = clamp(outer + inner * 0.8, 0.0, 1.0) * life;

    let heat = clamp((1.0 - max(d, 0.0) / max(reach, 0.02)) * (1.05 - t * 0.7), 0.0, 1.0);
    let glow = exp(-abs(d) * 16.0) * smoothstep(0.3, 0.6, n) * life * flare * 0.45;
    let embers = bolt_sparks(p, t, seed, 14u, 0.44, 0.007) * smoothstep(0.0, 0.05, d);
    let lit = flame * edge * tint.a;
    let light = (fire_color(tint.rgb, 0.1) * glow + fire_color(tint.rgb, 0.55) * embers)
        * edge * tint.a;
    return vec4<f32>(fire_color(tint.rgb, heat) * lit + light, lit * 0.8);
}
