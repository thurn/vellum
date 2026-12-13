// Project the same turning roof onto paper, slate and metal along the key.
// The upper circle is the fixed rail. The ribs cross it, with
// a wide opening admitting a brighter shaft once per quadrant.
fn moonlight(point: vec3<f32>) -> f32 {
    let at = point.xy - (point.z-lit.shade.w) * lit.key.xy / max(lit.key.z, 0.0001);
    let dome = at / (lit.shade.y*515.0) + vec2<f32>(0.19, -0.88);
    let r = length(dome);
    let theta = atan2(dome.x, -dome.y) - lit.sights.w * 0.15707963;
    let rib = smoothstep(0.058,0.32,abs(sin(theta*10.0)));
    let rail = smoothstep(0.009,0.045,abs(r-0.83));
    let outer = smoothstep(0.0,0.022,abs(r-0.89));
    let opening = smoothstep(0.75,0.998,cos(theta*4.0+0.63));
    return (0.06 + 0.94 * rib * rail * outer) * (0.73 + 1.72*opening);
}

// The held card's blue outline spills light onto nearby paper and the table.
// Distances follow the dimensions of the luminous rectangle in table space.
fn spill(point: vec3<f32>) -> f32 {
    let delta = point - lit.held.xyz;
    let uv = vec2<f32>(dot(delta,lit.across.xyz),dot(delta,lit.along.xyz));
    let edge = max(abs(uv)-0.42,vec2<f32>(0.0))*vec2<f32>(1.,1.4);
    let height = delta.z / max(lit.across.w,1.);
    return 1.0 / (1.0+5.0*dot(edge,edge)+0.55*height*height);
}

// The optional instruments use a separate pipeline so their moving
// lighting costs the ordinary Enhanced table nothing.
@fragment
fn fs_observatory(in: LitOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let shadow = lit_by_key(in.light_position);
    var color = lit_surface(in, front, shadow);
    if (in.material == CARD) {
        let light = moonlight(in.world);
        color = vec4<f32>(color.rgb * mix(vec3<f32>(0.65,0.71,0.81),
            vec3<f32>(1.02,1.04,1.06),min(light*1.19,1.0))
            + vec3<f32>(0.046,0.075,0.10)*max(0.0,light-1.0)*color.a*shadow,color.a);
        if (lit.across.w > 0.0) {
            color = vec4<f32>(color.rgb + color.a*spill(in.world)*vec3<f32>(0.0,0.20,0.32),color.a);
        }
    }
    return color * (1.0 - in.edge);
}

// Both the shadow and camera passes use the same fitted model.
struct Instrument {
    @location(0) p: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) surface: vec2<f32>,
    @location(3) joint: vec3<f32>,
};

// Both passes rotate the original positions about the same bearings.
// Normals rotate with the surface, without translating around the pivot.
fn articulate(value: vec3<f32>, joint: vec3<f32>, position: f32) -> vec3<f32> {
    if (joint.x == 0.0) { return value; }
    let phase = lit.sights.w * 0.62831853;
    let telescope = joint.z == 0.0;
    let angle = select(joint.z * (phase - 0.08*sin(10.0*phase)), 0.28*sin(phase), telescope);
    let axis = joint.xy * position;
    let v = select(value.xy,value.xz,telescope)-axis;
    let turned = v*cos(angle)+vec2<f32>(-v.y,v.x)*sin(angle)+axis;
    return select(vec3<f32>(turned,value.z),vec3<f32>(turned.x,value.y,turned.y),telescope);
}

fn observatory_position(v: Instrument) -> vec3<f32> {
    let side = v.surface.y;
    let offset = select(lit.sights.x, lit.sights.y, side > 0.0);
    let p = articulate(v.p,v.joint,1.0);
    let x = select(p.x, side * (offset + p.x), side != 0.0);
    return vec3<f32>(x * lit.shade.y, p.y * lit.shade.y,
        lit.shade.w + p.z * min(1.0,lit.shade.y));
}

@vertex
fn instrument_shadow(v: Instrument) -> @builtin(position) vec4<f32> {
    return lit.light_view_projection * vec4<f32>(observatory_position(v),1.0);
}

struct SurfacePoint {
    @builtin(position) clip: vec4<f32>,
    @location(0) point: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) @interpolate(flat) kind: u32,
};

@vertex
fn instrument_vertex(v: Instrument) -> SurfacePoint {
    var out: SurfacePoint;
    out.point = observatory_position(v);
    let clip = u.view_projection * vec4<f32>(out.point,1.0);
    let shake = vec2<f32>(u.shake.x, -u.shake.y) * 2.0 / u.target_size;
    out.clip = vec4<f32>(clip.xy + shake * clip.w, clip.zw);
    let normal = articulate(v.n,v.joint,0.0);
    out.normal = vec3<f32>(normal.x * v.surface.y, normal.yz) / vec3<f32>(lit.shade.yy, min(1.0,lit.shade.y));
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

// A hairline of flush brass. Only the graduated ends catch much light.
fn meridian(p: vec2<f32>, pixel: f32) -> f32 {
    let x = abs(p.x);
    let y = abs(p.y);
    let fade = smoothstep(200.0,430.0,x);
    let stop = select(lit.sights.x,lit.sights.y,p.x>0.0)-14.0;
    let wire = (0.15+0.69*fade)*(1.0-smoothstep(0.0,pixel+0.36,y));
    let step = round((x-stop+66.0)/6.0);
    let major = abs(step-4.0*round(step*0.25)) < 0.5;
    let d = abs(x-stop+66.0-step*6.0);
    let tick = (1.0-smoothstep(0.0,pixel+0.48,d)) *
        (1.0-smoothstep(0.0,pixel,y-select(2.3,4.9,major)));
    return max(wire,select(0.0,tick,step>=0.0 && step<=10.0));
}

// A partially eclipsed disc projected through the roof. Modulate the
// irradiance on the stone so the grain and occluding cards remain visible.
fn eclipse(p: vec2<f32>, pixel: f32) -> vec3<f32> {
    let q = p - vec2<f32>(lit.sights.z,0.0);
    let edge = length(q)-19.0;
    let shade = length(q-vec2<f32>(8.7,3.2))-18.3;
    let distance = max(edge,-shade);
    let core = 1.0-smoothstep(-pixel,pixel+0.8,distance);
    let fringe = exp(-abs(edge)*0.41)*smoothstep(-5.0,1.0,shade);
    let halo = exp(-length(q)*0.038);
    let width = 3.5 + max(q.y,0.0)*0.054;
    let beam = (q.x+0.52*q.y+8.0)/width;
    let shaft = (exp(-beam*beam)+0.21*exp(-0.12*beam*beam))*smoothstep(-6.0,20.0,q.y);
    return vec3<f32>(72.0,53.0,33.0)*core + vec3<f32>(0.14,3.2,4.1)*fringe
        + vec3<f32>(3.8,4.6,4.5)*halo + vec3<f32>(4.25,4.10,3.36)*shaft;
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
    let vis = 0.5 / max(0.001,nl*sqrt(nv*nv*(1.0-a2)+a2) + nv*sqrt(nl*nl*(1.0-a2)+a2));
    let fresnel = f0 + (1.0-f0)*pow(clamp(1.0-dot(v,h),0.0,1.0),5.0);
    return d * vis * fresnel;
}

// Intersect the reflected ray with the held card. Sample its visible
// artwork as a luminous surface, blurring the image on rougher brass.
fn reflected_card(point: vec3<f32>, ray: vec3<f32>, rough: f32) -> vec3<f32> {
    let normal = normalize(cross(lit.across.xyz,lit.along.xyz));
    let facing = dot(ray,normal);
    if (facing < 0.001) { return vec3<f32>(0.0); }
    let delta = lit.held.xyz-point;
    let t = dot(delta,normal)/facing;
    let hit = t*ray-delta;
    let uv = vec2<f32>(dot(hit,lit.across.xyz),-dot(hit,lit.along.xyz))+0.5;
    if (t <= 0.0 || any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return vec3<f32>(0.0);
    }
    let image = textureSampleLevel(pictures,picture_sampler,uv,i32(lit.held.w),rough*9.0);
    return image.rgb * image.rgb * vec3<f32>(1.0,1.4,1.8);
}

@fragment
fn instrument_fragment(input: SurfacePoint) -> @location(0) vec4<f32> {
    let world_pos = input.point;
    let p = world_pos.xy / lit.shade.y;
    let pixel = max(0.25, fwidth(p.x));
    let offset = select(lit.sights.x,lit.sights.y,p.x>0.0);
    let slot = vec2<f32>(abs(p.x)-offset+7.,abs(p.y)-clamp(abs(p.y),82.,130.));
    if (input.kind == 0u && length(slot)<39.0) { discard; }
    let distance = length(slot);
    let trim = (1.0-smoothstep(0.0,pixel+0.65,abs(distance-46.0)))*0.78;
    let inlay = max(meridian(p,pixel),trim);
    let light_space = lit.light_view_projection * vec4<f32>(world_pos, 1.0);
    let shadow = lit_by_key(light_space);
    let visible = clamp((shadow-1.0)/max(lit.shade.x,0.001)+1.0,0.0,1.0);
    let l = normalize(lit.key.xyz);
    let v = normalize(lit.eye.xyz-world_pos);
    let grain = vec2<f32>(p.x+p.y*0.71,p.y-p.x*0.47);
    let cloud = grain_noise(grain*0.012);
    let stratum = grain_noise(grain * vec2<f32>(0.014,0.114)+cloud*3.0);
    let vein = grain_noise(grain * vec2<f32>(0.082,0.31)+stratum*2.8);
    let grit = grain_noise(grain*vec2<f32>(0.51,1.46));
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
        base = vec3<f32>(0.022,0.038,0.071) * (0.04+0.59*wear+0.62*speck+0.40*stratum);
        let fissure = 1.0 - smoothstep(0.002,0.024,abs(vein+cloud*0.65-0.79));
        let fault = stratum+cloud*0.55+0.077*grit;
        let seam = 1.0 - smoothstep(0.0,0.042,abs(fault-0.84));
        let flake = 1.0 - smoothstep(0.0,0.035,abs(fault-0.88));
        base *= 1.0 - 0.25*fissure - 0.25*seam + 0.32*flake;
        ink = inlay;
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
    }
    let gap = max(0.0,offset-abs(p.x)-12.0+max(0.0,abs(p.y)-16.0)*0.88);
    let ao = select(0.56+0.44*smoothstep(0.0,16.0,world_pos.z/lit.shade.y),
        0.98-0.73*exp(-gap/7.0),stone);
    let ageing = smoothstep(0.55,0.85,wear) * select(0.0,0.78,metal);
    base = mix(base,vec3<f32>(0.034,0.101,0.093),ageing);
    let amount = select(ink,1.0-ageing,metal);
    base = mix(base,vec3<f32>(0.64,0.35,0.12),ink);
    n = normalize(n+vec3<f32>(grit-0.5,vein-0.5,0.0)*select(0.034,0.27,stone));
    let f0 = mix(vec3<f32>(select(0.04,0.026,stone)),base,amount);
    let diffuse_color = base * (1.0-amount);
    let reflected = reflect(-v,n);
    let rotation = lit.sights.w*0.62831853;
    let slit = normalize(vec3<f32>(0.65*cos(rotation),0.65*sin(rotation),0.76));
    let window = pow(max(0.0,dot(reflected,slit)),6.0/rough);
    let sky = vec3<f32>(0.15,0.19,0.26) + vec3<f32>(1.61,2.72,3.88)*window;
    let warm = pow(max(0.0,dot(reflected,normalize(vec3<f32>(0.87,-0.45,0.23)))),8.0);
    let environment = sky*(0.38+0.62*max(0.0,reflected.z)) + warm*vec3<f32>(0.97,0.47,0.17);
    let ambient = (diffuse_color*vec3<f32>(0.24,0.29,0.40) + f0*environment)*ao;
    let direct = (diffuse_color+polished(n,v,l,rough,f0)*1.45)*max(0.0,dot(n,l));
    let aperture = moonlight(world_pos);
    let top = world_pos.y / lit.shade.z;
    let skylight = 1.75+1.2*smoothstep(-0.06,0.85,top);
    let moon = vec3<f32>(0.66,0.79,1.0)*skylight;
    var color = ambient + direct*moon*visible*aperture;
    if (stone) {
        let tint = vec3<f32>(0.58,0.68,0.86);
        let opening = smoothstep(0.16,0.86,top);
        color *= mix(tint+0.10*opening,vec3<f32>(1.0),ink);
        // Grazing light catches the mineral grain inside each bright opening.
        color += vec3<f32>(0.035,0.079,0.107) * max(aperture-0.85,0.0)*visible*(0.4+wear);
        color *= 0.32+0.68*smoothstep(41.0,53.0,distance);
        let light = eclipse(p,pixel);
        color += base * light * visible * (1.0-ink);
        color += vec3<f32>(0.003,0.061,0.10)*exp(-length(vec2<f32>(gap,p.y))/12.0)*visible;
        color += vec3<f32>(0.46,0.25,0.064)*ink*visible*smoothstep(275.0,450.0,abs(p.x));
    } else if (glass) {
        // An image of the bright roof slit in the curved lens, with a
        // concentration of transmitted light along the opposite edge.
        let uv = vec2<f32>(n.x*sign(p.x)*0.6+n.z*0.8,n.y);
        let rim = length(uv);
        let focus = max(0.0,-uv.y)*smoothstep(0.19,0.54,rim);
        let glint = length((uv-vec2<f32>(0.30*cos(rotation),0.28*sin(rotation)))*vec2<f32>(1.0,1.65));
        color *= 0.41;
        color += vec3<f32>(0.01,0.49,0.66)*(0.025+2.9*focus+0.46*rim*rim);
        color += vec3<f32>(0.79,1.0,1.0)*exp(-glint*glint*59.0)*3.0;
    } else if (metal) {
        color += base * (0.06 + 0.24 * max(0.0,n.z));
    }
    if (!stone && !metal && !glass && world_pos.z < lit.shade.w) {
        color *= 0.105;
    }
    if (lit.across.w > 0.0) {
        let local = spill(world_pos);
        let to_card = normalize(lit.held.xyz-world_pos);
        let gleam = polished(n,v,to_card,max(0.36,rough),f0);
        color += (diffuse_color*5.0 + gleam*1.7 + vec3<f32>(0.18)) *
            vec3<f32>(0.02,0.94,1.9)*local*local;
        if (glass || metal) {
            color += reflected_card(world_pos,reflected,rough)*select(1.2,3.5,glass);
        }
    }
    // Bound the intensity so a nearby burst cannot white out the slate.
    if (lit.flash.w > 0.0) {
        let to_flash = lit.flash.xyz + vec3<f32>(0.0,0.0,26.0) - world_pos;
        let distance2 = dot(to_flash,to_flash);
        let direction = to_flash * inverseSqrt(max(distance2,0.001));
        let falloff = 21000.0 / (2600.0 + distance2);
        let bounce = diffuse_color + polished(n,v,direction,max(0.42,rough),f0);
        color += bounce * lit.flash_color.rgb * (lit.flash.w*falloff*max(0.0,dot(n,direction)));
    }
    // Keep the edges dark and compress bright metal highlights before
    // returning to the display-encoded color that the card pass composites.
    color *= 0.94-0.30*smoothstep(390.0,630.0,length(vec2<f32>(p.x,top*340.0)));
    return vec4<f32>(pow(color/(1.0+color),vec3<f32>(1.0/2.2)),1.0);
}
