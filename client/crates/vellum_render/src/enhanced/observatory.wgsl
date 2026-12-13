
// Static instrument positions are relative to each dial's centre. Both passes
// use the same placement, even when a card moves across the edge of a well.
struct Instrument {
    @location(0) p: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) surface: vec3<f32>,
};

fn observatory_position(v: Instrument) -> vec3<f32> {
    let axis = v.surface.y;
    let level = select(-0.26, 0.63, axis < 0.0);
    let origin = vec3<f32>(axis * lit.shade.y, level * lit.shade.z, lit.shade.w);
    return origin + v.p * v.surface.z * vec3<f32>(lit.shade.yy, min(1.0,lit.shade.y));
}

@vertex
fn instrument_shadow(v: Instrument) -> @builtin(position) vec4<f32> {
    return lit.light_view_projection * vec4<f32>(observatory_position(v),1.0);
}

struct SurfacePoint {
    @builtin(position) clip: vec4<f32>,
    @location(0) point: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) local: vec2<f32>,
    @location(3) @interpolate(flat) kind: u32,
};

@vertex
fn instrument_vertex(v: Instrument) -> SurfacePoint {
    var out: SurfacePoint;
    out.point = observatory_position(v);
    let clip = u.view_projection * vec4<f32>(out.point,1.0);
    let shake = vec2<f32>(u.shake.x, -u.shake.y) * 2.0 / u.target_size;
    out.clip = vec4<f32>(clip.xy + shake * clip.w, clip.zw);
    out.normal = v.n / vec3<f32>(lit.shade.yy, min(1.0,lit.shade.y));
    out.local = v.p.xy;
    out.kind = u32(v.surface.x);
    return out;
}

fn grain_hash(p: vec2<f32>) -> f32 {
    var q = fract(p.xyx * vec3<f32>(0.1031,0.1030,0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn grain_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let t = f*f*(3.0-2.0*f);
    return mix(mix(grain_hash(cell),grain_hash(cell+vec2<f32>(1,0)),t.x),
        mix(grain_hash(cell+vec2<f32>(0,1)),grain_hash(cell+1.0),t.x),t.y);
}

// A polished lip, two engraved circles and small gold star points surround
// each opening. Use table coordinates for the slate across the centre seam.
fn inlay(p: vec2<f32>, radius: f32, wear: f32) -> f32 {
    let angle = atan2(p.y, p.x);
    let zone = 1.0 - smoothstep(184.0, 188.0, radius);
    let scale = abs(fract(angle * 19.09859 + 0.5) - 0.5);
    let ticks = (1.0-smoothstep(0.025,0.10,scale)) * (1.0-smoothstep(2.0,3.0,abs(radius-161.0)));
    let rim = min(abs(radius-155.0), abs(radius-166.0));
    let orbit = abs(length(p - vec2<f32>(-12, 26)) - 192.0);
    let phase = fract(angle * 3.81972 + 0.5) - 0.5;
    let star = abs(phase)*46.0 + abs(radius-176.0)*0.56;
    let lines = 1.0 - smoothstep(0.1,1.0,min(rim,orbit));
    return (0.2 + 0.65 * wear) * max(lines,zone * max(ticks,1.0-smoothstep(1.2,2.4,star)));
}

// Cook-Torrance with GGX distribution, correlated Smith visibility and
// Schlick Fresnel. The environment is a broad blue sky with bright windows.
fn polished(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32, f0: vec3<f32>) -> vec3<f32> {
    let h = normalize(l + v);
    let nh = max(0.0,dot(n,h));
    let nv = max(0.001,dot(n,v));
    let nl = max(0.001,dot(n,l));
    let a2 = rough*rough*rough*rough;
    let denominator = nh*nh*(a2-1.0) + 1.0;
    let d = a2 / (3.141593 * denominator * denominator);
    let vis = 0.5 / (nl*sqrt(nv*nv*(1.0-a2)+a2) + nv*sqrt(nl*nl*(1.0-a2)+a2));
    let fresnel = f0 + (1.0-f0)*pow(clamp(1.0-dot(v,h),0.0,1.0),5.0);
    return d * vis * fresnel;
}

@fragment
fn instrument_fragment(input: SurfacePoint) -> @location(0) vec4<f32> {
    let world_pos = input.point;
    let p = world_pos.xy / lit.shade.y;
    let radius = length(input.local);
    let light_space = lit.light_view_projection * vec4<f32>(world_pos, 1.0);
    let shadow = lit_by_key(light_space);
    let visible = clamp((shadow-1.0)/max(lit.shade.x,0.001)+1.0,0.0,1.0);
    let l = normalize(lit.key.xyz);
    let v = normalize(lit.eye.xyz-world_pos);
    let grain = vec2<f32>(p.x+p.y*0.71,p.y-p.x*0.3);
    let cloud = grain_noise(grain*0.012);
    let stratum = grain_noise(grain * vec2<f32>(0.018,0.067)+cloud*3.0);
    let vein = grain_noise(grain * vec2<f32>(0.053,0.24)+stratum*2.8);
    let grit = grain_noise(grain*0.54);
    let speck = grain_hash(floor(p*1.7));
    let wear = 0.46*cloud+0.30*vein+0.24*grit;
    var n = normalize(input.normal);
    let metal = input.kind == 1u || input.kind == 2u || input.kind >= 5u;
    let glass = input.kind == 4u;
    let stone = input.kind == 0u;
    var rough = 0.40+0.21*(wear-0.5);
    var base = vec3<f32>(0.48,0.245,0.067);
    var ink = 0.0;
    if (stone) {
        rough = 0.73 + 0.15*(vein-0.5);
        base = vec3<f32>(0.041,0.049,0.075) * (0.38+0.67*wear+0.18*speck+0.32*stratum);
        let fissure = 1.0 - smoothstep(0.002,0.024,abs(vein+cloud*0.65-0.79));
        base *= 1.0 - 0.22*fissure;
        ink = inlay(input.local,radius,wear);
    } else if (input.kind == 2u) {
        base = vec3<f32>(0.17,0.069,0.024);
        rough = 0.55;
    } else if (input.kind == 3u) {
        base = vec3<f32>(0.009,0.028,0.057);
        rough = 0.44;
    } else if (glass) {
        base = vec3<f32>(0.01,0.098,0.155);
        rough = 0.19;
    } else if (input.kind == 5u) {
        base = vec3<f32>(0.76,0.465,0.18);
        rough = 0.35;
    } else if (input.kind == 6u) {
        base = vec3<f32>(0.38,0.414,0.43);
    }
    let depth = (lit.shade.w-world_pos.z)/min(lit.shade.y,1.0);
    let ao = clamp(1.0-0.029*depth,0.21,1.0);
    let ageing = smoothstep(0.55,0.85,wear) * select(0.0,0.78,metal);
    base = mix(base,vec3<f32>(0.034,0.101,0.093),ageing);
    let amount = select(ink,1.0-ageing,metal);
    base = mix(base,vec3<f32>(0.53,0.29,0.103),ink);
    n = normalize(n+vec3<f32>(grit-0.5,vein-0.5,0.0)*select(0.044,0.18,stone));
    let f0 = mix(vec3<f32>(0.04),base,amount);
    let diffuse_color = base * (1.0-amount);
    let reflected = reflect(-v,n);
    let window = pow(max(0.0,dot(reflected,normalize(vec3<f32>(-0.56,0.35,0.76)))),6.0/rough);
    let sky = vec3<f32>(0.15,0.19,0.26) + vec3<f32>(0.61,0.72,0.88)*window;
    let warm = pow(max(0.0,dot(reflected,normalize(vec3<f32>(0.87,-0.45,0.23)))),8.0);
    let environment = sky*(0.38+0.62*max(0.0,reflected.z)) + warm*vec3<f32>(0.97,0.47,0.17);
    let ambient = (diffuse_color*vec3<f32>(0.24,0.29,0.40) + f0*environment)*ao;
    let direct = (diffuse_color+polished(n,v,l,rough,f0)*1.45)*max(0.0,dot(n,l));
    let aperture = moonlight(world_pos);
    let pool = exp(-pow(abs(p.x+0.68*p.y+294.0)/99.0,2.0));
    let spill = exp(-abs(radius-148.0)*0.019);
    let moon = vec3<f32>(0.64,0.72,0.85)+pool*vec3<f32>(0.19,0.53,0.86);
    var color = ambient + direct*moon*visible*aperture;
    color += diffuse_color*vec3<f32>(0.17,0.46,0.95)*spill*ao;
    if (glass) {
        let rim = pow(1.0-clamp(dot(n,v),0.0,1.0),2.0);
        color += vec3<f32>(0.045,0.64,1.26)*(rim+0.8*window)*ao;
    }
    // Treat the glow as a small area source. Limit the near-field intensity
    // so a burst on the floor never whites out the playing surface.
    if (lit.flash.w > 0.0) {
        let to_flash = lit.flash.xyz + vec3<f32>(0.0,0.0,26.0) - world_pos;
        let distance2 = dot(to_flash,to_flash);
        let direction = to_flash * inverseSqrt(max(distance2,0.001));
        let falloff = 3500.0 / (1200.0 + distance2);
        let bounce = diffuse_color + polished(n,v,direction,max(0.42,rough),f0);
        color += bounce * lit.flash_color.rgb * (lit.flash.w*falloff*max(0.0,dot(n,direction)));
    }
    // Keep the edges dark and compress bright metal highlights before
    // returning to the display-encoded color that the card pass composites.
    color *= 0.82-0.29*smoothstep(310.0,600.0,length(p));
    return vec4<f32>(pow(color/(1.0+color),vec3<f32>(1.0/2.2)),1.0);
}
