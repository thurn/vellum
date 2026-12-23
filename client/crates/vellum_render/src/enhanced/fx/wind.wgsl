// Procedural Enhanced-tier wind for airbend (Arena, recording `VD56jU2JIbo` at 9:38.0).
//
// `Vfx::WindRings`, round a card (one shot over `t` in `[0, 1]`): thin pale arcs sweep round it
// on wide tilted rings over a faint mist, then draw in to one bright circle that closes on the
// card's edge and goes out in a puff. The card's face stays clear until the circle closes.
//
// Zero texture samples; smooth quad-edge feathering.

const VFX_WIND_RINGS: u32 = 65u;
const BLOOM_GAIN_WIND: f32 = 0.20;

// One arc of wind: an ellipse with half-axes `radii` turned by `lean`, lit from its head at the
// angle `head` back along `tail` of the way round. Returns its strength, and how far `p` lies
// from the ellipse as a share of its size.
fn wind_arc(p: vec2<f32>, radii: vec2<f32>, lean: f32, head: f32, thin: f32) -> f32 {
    let c = cos(lean);
    let s = sin(lean);
    let q = vec2<f32>(c * p.x + s * p.y, c * p.y - s * p.x) / radii;
    let off = abs(length(q) - 1.0) * radii.y;
    let behind = fract((head - atan2(q.y, q.x)) / 6.2832);
    let along = pow(1.0 - behind, 1.6) * smoothstep(0.0, 0.03, behind);
    // The line thins toward its tail and glows a little to each side.
    let line = 1.0 - smoothstep(0.0, thin * (0.35 + along), off);
    return (line + 0.22 * exp(-off / (thin * 4.0))) * along;
}

fn shade_wind_rings(
    uv: vec2<f32>,
    t: f32,
    seed: f32,
    aspect: f32,
    tint: vec4<f32>,
) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, max(aspect, 0.1));
    let dist = length(p);
    let edge = vfx_quad_edge(uv, 0.75);

    // 1. Three arcs that race round and draw in.
    let sweep = smoothstep(0.0, 0.10, t) * (1.0 - smoothstep(0.62, 0.82, t));
    let wide = mix(1.0, 0.72, smoothstep(0.15, 0.80, t));
    let spin = t * 11.0 + seed * 6.283;
    let arcs = wind_arc(p, vec2<f32>(0.43, 0.25) * wide, 0.22, spin, 0.0085)
        + wind_arc(p, vec2<f32>(0.33, 0.28) * wide, -0.50, spin * 0.9 + 2.3, 0.007)
        + wind_arc(p, vec2<f32>(0.27, 0.18) * wide, 0.75, spin * 1.15 + 4.2, 0.006);

    // 2. Mist blown along with them, kept off the card's face.
    let n = vfx_fbm(p * 7.0 + vec2<f32>(seed * 5.0 - t * 2.2, t * 1.4));
    let mist = smoothstep(0.42, 0.80, n) * exp(-pow((dist - 0.22) / 0.10, 2.0)) * sweep;

    // 3. The circle that closes on the card and goes out.
    let close = smoothstep(0.55, 0.72, t) * (1.0 - smoothstep(0.82, 1.0, t));
    let radius = mix(0.27, 0.185, smoothstep(0.55, 0.85, t));
    let ripple = (n - 0.5) * 0.02;
    let rim = exp(-pow((dist - radius + ripple) / 0.011, 2.0))
        + 0.35 * exp(-pow((dist - radius) / 0.045, 2.0));

    let light = clamp(arcs * sweep + rim * close * 0.9, 0.0, 1.0);
    let body = clamp(light + mist * 0.5, 0.0, 1.0) * edge * tint.a;
    let color = mix(tint.rgb, vec3<f32>(1.0), light * 0.8);
    return vec4<f32>(color * body, body * 0.55);
}
