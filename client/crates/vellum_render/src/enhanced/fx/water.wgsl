// Water round a surface on the stack, and the wave it leaves as it goes. MTG Arena draws both for
// an ability with a waterbend cost (`Z7v8MeRXmR0` 7:29.4-7:31.0 and 5:43.6-5:44.3).
//
// `Vfx::WaterRing` loops (`t` is a wrapped clock in seconds). Two clear bands of water take turns:
// one enters at the right and sweeps over the top to the left side, and before it has gone the
// other enters at the right and sweeps under the bottom to the left side. Both lie behind the
// card, so nothing is drawn inside its edge.
//
// `Vfx::WaterWave` plays once (`t` is its progress, 0 to 1): a thick wave with white foam enters at
// the lower right, curls round the left of where the card was, and leaves at the upper right in
// drops. Zero texture samples. Water is lit, not glowing, so neither adds to the bloom.

const VFX_WATER_RING: u32 = 59u;
const VFX_WATER_WAVE: u32 = 60u;

// Must match `WATER_RING_PAD` in `kit_frame::frame::vfx`.
const WATER_RING_PAD: f32 = 0.55;
// How long the two bands take to come round again, in seconds.
const WATER_RING_PERIOD: f32 = 1.6;
// The bands' speed, in radians a second, and their length, in radians.
const WATER_RING_SPEED: f32 = 6.4;
const WATER_RING_LENGTH: f32 = 4.2;

// How much of a band covers a point at the angle `a` from its entry and `off` card widths from its
// middle line, `width` card widths to each side, whose head is at `head` and tail at `tail`: x is
// its body and y its bright rim. Both ends taper to a round tip.
fn water_band(a: f32, off: f32, head: f32, tail: f32, width: f32) -> vec2<f32> {
    let along = min(head - a, a - tail);
    let taper = sqrt(clamp(along / 0.75, 0.0, 1.0));
    let w = max(width * taper, 0.0001);
    let body = (1.0 - smoothstep(w - 0.012, w + 0.004, abs(off))) * step(0.0, along);
    let rim = body * smoothstep(w * 0.55, w, abs(off));
    return vec2<f32>(body, rim);
}

fn shade_water_ring(uv: vec2<f32>, t: f32, seed: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    let frame = highlight_frame(uv, aspect, WATER_RING_PAD);
    let p = frame.xy;
    let half = frame.zw;
    let d = highlight_sd_box(p, half, 0.045);
    if (d < 0.0) {
        return vec4<f32>(0.0);
    }
    // The oval the bands follow runs just outside the card's sides and well clear of its ends.
    // It is squarer than an ellipse, so the water keeps clear of the card's corners.
    let oval = vec2<f32>(half.x + 0.08, half.y + 0.26);
    let r = abs(p) / oval;
    let e = pow(pow(r.x, 2.5) + pow(r.y, 2.5), 0.4);
    let off = (e - 1.0) * length(p) / max(e, 0.001);
    let top = p.y < 0.0;
    // From 0 at the right to pi at the left, by way of the top or the bottom.
    let a = atan2(abs(p.y) / oval.y, p.x / oval.x);

    var body = 0.0;
    var rim = 0.0;
    var flow = 0.0;
    // A band goes on past the card's left side a little way, so each half also shows the end of
    // the other half's band. It fades in as it enters, so it has no cut edge at the right.
    for (var i = 0; i < 2; i++) {
        let mine = (i == 0) == top;
        let angle = select(6.2831853 - a, a, mine);
        let clock = fract(t / WATER_RING_PERIOD + 0.36 + 0.58 * f32(i)) * WATER_RING_PERIOD;
        let head = clock * WATER_RING_SPEED - 0.3;
        let band = water_band(angle, off, head, head - WATER_RING_LENGTH, 0.155)
            * smoothstep(0.0, 0.7, angle)
            * (1.0 - smoothstep(3.3, 4.0, angle));
        body = max(body, band.x);
        rim = max(rim, band.y);
        flow = select(flow, angle - head, band.x > 0.0);
    }

    // Long pale lights slide along the water with it.
    let streak = vfx_noise(vec2<f32>(flow * 2.2 + seed * 17.0, off * 16.0 + seed * 5.0));
    let light = smoothstep(0.66, 0.76, streak) * body * (1.0 - smoothstep(0.06, 0.12, abs(off)));
    let glow = exp(-d / 0.09) * 0.32;

    let edge = vfx_quad_edge(uv, 0.90) * tint.a;
    let deep = tint.rgb;
    let pale = mix(deep, vec3<f32>(1.0), 0.45);
    let alpha = clamp(body * 0.42 + rim * 0.16 + light * 0.25, 0.0, 0.85);
    let rgb = mix(deep, pale, clamp(rim * 0.7 + light, 0.0, 1.0)) * alpha + deep * glow * (1.0 - alpha);
    return vec4<f32>(rgb, alpha) * edge;
}

fn shade_water_wave(uv: vec2<f32>, t: f32, seed: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    // `p` is in half widths of the quad, its y down the screen.
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(2.0, 2.0 * aspect);
    let oval = vec2<f32>(0.62, 0.62 * aspect);
    let e = length(p / oval);
    let off = (e - 1.0) * length(p) / max(e, 0.001);
    // From 0 at the lower right, clockwise by the left side, to the upper right.
    let turn = atan2(p.y / oval.y, p.x / oval.x) - 0.25;
    let a = select(turn, turn + 6.2831853, turn < 0.0);
    let head = 5.3 * (1.0 - pow(1.0 - clamp(t / 0.62, 0.0, 1.0), 1.8));
    let tail = 5.4 * smoothstep(0.55, 1.0, t) - 0.35;

    // The crest swells and its edges ripple as it runs.
    let ripple = vfx_noise(vec2<f32>(a * 3.0 - t * 5.0, seed * 9.0)) - 0.5;
    let ahead = clamp((head - a) / 1.6, 0.0, 1.0);
    let behind = clamp((a - tail) / 1.1, 0.0, 1.0);
    let enters = smoothstep(-0.1, 0.9, a);
    let w = (0.225 * sqrt(ahead) * sqrt(behind) + ripple * 0.05 * ahead * behind) * enters;
    let inside = step(a, head) * step(tail, a) * step(0.0, w);
    let body = inside * (1.0 - smoothstep(w - 0.012, w + 0.006, abs(off)));

    // Foam lies in long white tongues along the water, and tips its head and tail.
    let sway = (vfx_noise(vec2<f32>(a * 2.0 - t * 4.0, seed * 5.0)) - 0.5) * 0.16;
    let grain = vfx_noise(vec2<f32>(a * 1.5 - t * 5.0 + seed * 13.0, (off + sway) * 12.0 + 4.0));
    let tips = smoothstep(0.72, 0.95, max(1.0 - ahead, 1.0 - behind));
    let foam = body * smoothstep(0.69 - 0.42 * tips, 0.74 - 0.42 * tips, grain);
    let shade = body * smoothstep(0.02, 0.14, off);

    // Drops thrown from the two ends as the wave breaks, each at its own place in its cell.
    let q = p * 7.0 + vec2<f32>(seed * 11.0, -t * 2.0);
    let cell = floor(q);
    let h = vfx_hash(cell);
    let at = vec2<f32>(vfx_hash(cell + vec2<f32>(3.1, 7.7)), vfx_hash(cell + vec2<f32>(9.2, 1.4)));
    let r = 0.07 + 0.15 * h * h;
    let spot = fract(q) - vec2<f32>(0.24) - at * 0.52;
    let near = exp(-abs(off) * 3.5) * smoothstep(0.4, 0.65, t)
        * max(exp(-abs(a - head) * 1.6), exp(-abs(a - tail) * 1.6));
    let drops = step(0.55, h) * (1.0 - smoothstep(r - 0.05, r, length(spot)))
        * smoothstep(0.12, 0.3, near) * vfx_oval_edge(uv, 0.72);

    let deep = tint.rgb;
    let water = mix(mix(deep, vec3<f32>(1.0), 0.12), deep * 0.72, shade);
    let white = clamp(foam + drops * (1.0 - body) * 0.8, 0.0, 1.0);
    let edge = vfx_oval_edge(uv, 0.88) * tint.a * (1.0 - smoothstep(0.92, 1.0, t));
    let alpha = clamp(body * 0.88 + drops * 0.7, 0.0, 0.95);
    return vec4<f32>(mix(water, vec3<f32>(0.94, 0.97, 1.0), white) * alpha, alpha) * edge;
}
