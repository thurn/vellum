// The light round a permanent whose station ability is on the stack. All three are in card widths
// from the middle of the card, y down the screen. Zero texture samples.
//
// `Vfx::StationField` loops (`t` is a wrapped clock in seconds) from the activation until the
// ability leaves the stack: six blue panels fill a hexagon that shows past the card's edges, a
// brighter light hugs the card, and every two seconds a thin ring leaves it over a faint comb of
// hexagons (`T3rHEyTB-xw` 5:21.6 to 5:25.4). Nothing is drawn over the card.
//
// `Vfx::StationUnfold` plays once (`t` is its progress, 0 to 1) as the ability is activated: a
// cyan flare in the field, and three sheets of a blueprint that open one after another and fade
// in the same order (`T3rHEyTB-xw` 5:20.3 to 5:21.4).
//
// `Vfx::StationFill` plays once as the ability resolves: the card and its field flash cyan while
// short streaks fall into the card's upper right corner (`T3rHEyTB-xw` 5:33.1 to 5:33.8).

const VFX_STATION_FIELD: u32 = 66u;
const VFX_STATION_UNFOLD: u32 = 67u;
const VFX_STATION_FILL: u32 = 68u;

// Must match `STATION_FIELD_PAD` in `kit_frame::frame::vfx`.
const STATION_FIELD_PAD: f32 = 0.62;
// Must match `size` in `data/client/effects/station-unfold.json` and `station-fill.json`.
const STATION_UNFOLD_SIZE: f32 = 3.0;
const STATION_FILL_SIZE: f32 = 3.2;
// Half a card, in card widths.
const STATION_CARD: vec2<f32> = vec2<f32>(0.5, 0.698);
// Where the plate of charge counters lies on the card, as `counter` in `data/client/badges.json`
// places it.
const STATION_PLATE_AT: vec2<f32> = vec2<f32>(-0.345, 0.575);
const STATION_PLATE_HALF: vec2<f32> = vec2<f32>(0.095, 0.095);
// The time from one ring to the next, in seconds.
const STATION_RING_PERIOD: f32 = 2.0;

// The hexagon round a card of half extents `half`, with a corner at the left and the right: x is
// how far out `p` is, 1 on its edge, and y is 1 on a panel and 0 in the gap between two.
fn station_hexagon(p: vec2<f32>, half: vec2<f32>) -> vec2<f32> {
    let q = abs(p) / (half + vec2<f32>(0.27, 0.19));
    let gap = min(abs(p.y), abs(q.x - 0.5 * q.y) * 0.8);
    return vec2<f32>(max(q.y, q.x + 0.5 * q.y), smoothstep(0.010, 0.022, gap));
}

// The lines of a comb of hexagons, 1 on a line.
fn station_comb(p: vec2<f32>) -> f32 {
    let cell = vec2<f32>(1.0, 1.7320508);
    let q = p * 4.4;
    let a = abs(q - cell * round(q / cell));
    let b = abs(q - cell * (floor(q / cell) + vec2<f32>(0.5)));
    let n = select(b, a, dot(a, a) < dot(b, b));
    return smoothstep(0.43, 0.48, max(n.x, 0.5 * n.x + 0.8660254 * n.y));
}

fn shade_station_field(uv: vec2<f32>, t: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    let frame = highlight_frame(uv, aspect, STATION_FIELD_PAD);
    let p = frame.xy;
    let half = frame.zw;
    let d = highlight_sd_box(p, half, 0.045);
    if (d < 0.0) {
        return vec4<f32>(0.0);
    }
    let hexagon = station_hexagon(p, half);
    let inside = (1.0 - smoothstep(0.985, 1.005, hexagon.x)) * hexagon.y;
    let rim = inside * smoothstep(0.93, 0.975, hexagon.x);
    let close = exp(-d * 11.0);

    // The ring starts at half a period, so that a clock at zero shows none.
    let cycle = fract(t / STATION_RING_PERIOD + 0.5) * STATION_RING_PERIOD;
    let u = clamp(cycle / 0.9, 0.0, 1.0);
    let far = 1.0 - pow(1.0 - u, 2.0);
    let r = length(p / (half + vec2<f32>(0.46, 0.38)));
    let out = mix(0.62, 1.0, far);
    let gone = 1.0 - smoothstep(0.35, 1.0, u);
    let ring = (1.0 - smoothstep(0.004, 0.016, abs(r - out))) * gone;
    let comb = station_comb(p) * step(r, out) * gone * 0.28;

    let deep = tint.rgb * vec3<f32>(0.30, 0.42, 0.80);
    let pale = mix(tint.rgb, vec3<f32>(1.0), 0.45);
    let light = clamp(rim * 0.45 + close + ring * 0.8 + comb, 0.0, 1.0);
    let alpha = clamp(max(inside * 0.52, light), 0.0, 0.95) * tint.a * vfx_quad_edge(uv, 0.93);
    let color = mix(deep, mix(tint.rgb, pale, max(ring, close * close)), light);
    return vec4<f32>(color * alpha, alpha);
}

// One sheet of a blueprint, `half` large about `at`, open by `open`: x is its body and y its lines.
// `drawing` puts a circle and an arc on it, and otherwise it has rows of writing and a box.
fn station_sheet(p: vec2<f32>, at: vec2<f32>, half: vec2<f32>, open: f32, drawing: bool) -> vec2<f32> {
    let q = (p - at) / vec2<f32>(1.0, max(open, 0.02));
    let d = highlight_sd_box(q, half, 0.035);
    let body = 1.0 - smoothstep(-0.006, 0.004, d);
    let edge = 1.0 - smoothstep(0.006, 0.014, abs(d + 0.012));
    let s = q / half;
    let rows = step(0.55, fract(s.y * 4.5)) * step(-0.8, s.x) * step(s.x, 0.12) * step(-0.55, s.y) * step(s.y, 0.8);
    let box_d = highlight_sd_box(s - vec2<f32>(0.5, 0.1), vec2<f32>(0.28, 0.5), 0.05);
    let picture = 1.0 - smoothstep(0.02, 0.06, abs(box_d));
    let globe = length(q - vec2<f32>(half.x * 0.35, 0.0));
    let orbit = length(q + vec2<f32>(half.x * 0.9, half.y * 0.6));
    let drawn = (1.0 - smoothstep(0.075, 0.09, globe)) * 0.7
        + (1.0 - smoothstep(0.006, 0.014, abs(globe - 0.15)))
        + (1.0 - smoothstep(0.006, 0.014, abs(orbit - half.x * 1.35)));
    let content = select(rows * 0.55 + picture * 0.6, drawn, drawing) * step(d, -0.02);
    return vec2<f32>(body, clamp(edge + content, 0.0, 1.0) * body);
}

// How open and how clear a sheet is that comes at `start` and goes at `to`.
fn station_shown(t: f32, start: f32, to: f32) -> vec2<f32> {
    return vec2<f32>(smoothstep(start, start + 0.09, t), smoothstep(start, start + 0.03, t) * (1.0 - smoothstep(to, to + 0.15, t)));
}

fn shade_station_unfold(uv: vec2<f32>, t: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, aspect) * STATION_UNFOLD_SIZE;
    let a = station_shown(t, 0.16, 0.66);
    let b = station_shown(t, 0.29, 0.76);
    let c = station_shown(t, 0.36, 0.84);
    let first = station_sheet(p, vec2<f32>(-0.36, -0.50), vec2<f32>(0.33, 0.43), a.x, false) * a.y;
    let second = station_sheet(p, vec2<f32>(0.10, 0.50), vec2<f32>(0.40, 0.30), b.x, false) * b.y;
    let third = station_sheet(p, vec2<f32>(0.22, -0.16), vec2<f32>(0.42, 0.33), c.x, true) * c.y;
    let sheets = max(first, max(second, third));

    // The field flares as the ability leaves the card.
    let d = highlight_sd_box(p, STATION_CARD, 0.045);
    let hexagon = station_hexagon(p, STATION_CARD);
    let flare = smoothstep(0.0, 0.1, t) * (1.0 - smoothstep(0.25, 0.7, t)) * step(0.0, d)
        * (1.0 - smoothstep(0.985, 1.005, hexagon.x)) * hexagon.y;

    let line = mix(tint.rgb, vec3<f32>(1.0), 0.35);
    let alpha = clamp(max(sheets.x * 0.34 + sheets.y * 0.6, flare * 0.75), 0.0, 0.95) * tint.a;
    let color = mix(tint.rgb * vec3<f32>(0.55, 0.85, 1.0), line, clamp(sheets.y + flare * 0.5, 0.0, 1.0));
    return vec4<f32>(color * alpha, alpha);
}

fn shade_station_fill(uv: vec2<f32>, t: f32, seed: f32, aspect: f32, tint: vec4<f32>) -> vec4<f32> {
    let p = (uv - vec2<f32>(0.5)) * vec2<f32>(1.0, aspect) * STATION_FILL_SIZE;
    let d = highlight_sd_box(p, STATION_CARD, 0.045);
    let flash = smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.34, 0.86, t));
    let hexagon = station_hexagon(p, STATION_CARD);
    let field = (1.0 - smoothstep(0.985, 1.02, hexagon.x)) * step(0.0, d);
    let card = 1.0 - smoothstep(-0.01, 0.0, d);
    let halo = exp(-max(d, 0.0) * 7.0) * step(0.0, d);

    // Streaks run down four lanes into the corner, and the last of them is in before the light
    // has gone.
    let corner = STATION_CARD * vec2<f32>(0.86, -0.92);
    let along = vec2<f32>(0.371, -0.928);
    let away = p - corner;
    let s = dot(away, along);
    let across = dot(away, vec2<f32>(-along.y, along.x)) * 11.0 + 2.0;
    let lane = floor(across);
    let h = vfx_hash(vec2<f32>(lane * 3.7 + 1.3, seed * 17.0 + 2.9));
    let dash = fract(s * 2.3 + t * 5.0 + h);
    let laned = step(0.0, lane) * step(lane, 3.0) * smoothstep(0.08, 0.2, fract(across)) * (1.0 - smoothstep(0.8, 0.92, fract(across)));
    let reach = 0.95 * (1.0 - smoothstep(0.35, 0.92, t));
    let streaks = laned * smoothstep(0.42, 0.50, dash) * (1.0 - smoothstep(0.93, 1.0, dash))
        * step(0.0, s) * (1.0 - smoothstep(reach - 0.25, reach, s)) * smoothstep(0.06, 0.18, t);
    let landing = exp(-dot(away, away) * 40.0) * smoothstep(0.12, 0.25, t) * (1.0 - smoothstep(0.6, 0.95, t));

    let lit = clamp(max(card * flash * 0.88, max(field * flash * 0.9, halo * flash * 0.8)), 0.0, 1.0);
    let bright = clamp(max(streaks, landing), 0.0, 1.0);
    // Arena's plate keeps its new count in sight through the flash.
    let plate = 1.0 - smoothstep(-0.01, 0.01, highlight_sd_box(p - STATION_PLATE_AT, STATION_PLATE_HALF, 0.02));
    let alpha = clamp(max(lit * (1.0 - 0.9 * plate), bright), 0.0, 0.95) * tint.a * vfx_quad_edge(uv, 0.9);
    let color = mix(tint.rgb, vec3<f32>(0.90, 1.0, 1.0), clamp(card * flash * 0.55 + bright * 0.5, 0.0, 1.0));
    return vec4<f32>(color * alpha, alpha);
}
