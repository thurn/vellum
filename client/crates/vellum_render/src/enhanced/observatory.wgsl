// A wheel's bearing, gearing and rack attachment are properties of the
// mesh. The camera and light see exactly the same pose at each instant.
struct Instrument {
    @location(0) p: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) surface: vec2<f32>,
    @location(3) joint: vec4<f32>,
};

fn stroke(v: Instrument) -> f32 {
    if (v.surface.y >= 2.) {
        return lit.upper.z;
    }
    return select(lit.travel.x,lit.travel.y,v.p.x>0.);
}

fn turned(v: Instrument, value: vec3<f32>, pivot: vec2<f32>) -> vec3<f32> {
    let angle = stroke(v)*v.joint.z + (lit.travel.z + select(lit.wheels.y,lit.wheels.z,v.p.x>0.))*v.joint.w;
    let d = value.xy - pivot;
    return vec3<f32>(pivot + d*cos(angle) + vec2<f32>(-d.y,d.x)*sin(angle), value.z);
}

fn position_in_case(v: Instrument) -> vec3<f32> {
    if (v.surface.y >= 2.) {
        var top = turned(v,v.p,v.joint.xy);
        if (v.surface.y == 4.) {
            top.y = select(lit.upper.y-90.,lit.upper.w,v.p.y > 0.);
        } else {
            top.x += sign(v.p.x)*lit.upper.x + select(0.,stroke(v),v.surface.y==3.);
            top.y += lit.upper.y;
        }
        return vec3<f32>(top.xy*lit.shade.y,lit.shade.w+top.z*min(1.,lit.shade.y));
    }
    let p = turned(v,v.p,v.joint.xy) + vec3<f32>(stroke(v)*v.surface.y,0.,0.);
    return vec3<f32>((p.xy+vec2<f32>(sign(v.p.x)*lit.wheels.x,0.))*lit.shade.y,lit.shade.w+p.z*min(1.0,lit.shade.y));
}

@vertex
fn instrument_shadow(v: Instrument) -> @builtin(position) vec4<f32> {
    return lit.light_view_projection * vec4<f32>(position_in_case(v),1.0);
}

struct SurfacePoint {
    @builtin(position) clip: vec4<f32>,
    @location(0) point: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) @interpolate(flat) kind: u32,
    @location(3) local: vec2<f32>,
    @location(4) radial: vec2<f32>,
};

@vertex
fn instrument_vertex(v: Instrument) -> SurfacePoint {
    var out: SurfacePoint;
    out.point = position_in_case(v);
    let clip = u.view_projection * vec4<f32>(out.point,1.0);
    let shake = vec2<f32>(u.shake.x, -u.shake.y) * 2.0 / u.target_size;
    out.clip = vec4<f32>(clip.xy + shake * clip.w, clip.zw);
    out.normal = turned(v,v.n,vec2<f32>(0.0)) / vec3<f32>(lit.shade.yy,min(1.0,lit.shade.y));
    out.kind = u32(v.surface.x);
    out.local = select(v.p.xy, out.point.xy/lit.shade.y, v.surface.y >= 2. && out.kind == 0u);
    let anchor = vec2<f32>(sign(v.p.x)*458.,0.);
    out.radial = out.point.xy/lit.shade.y - vec2<f32>(sign(v.p.x)*lit.wheels.x,0.) - select(anchor,v.joint.xy,v.joint.x != 0.);
    if (v.surface.y >= 2.) {
        out.radial = v.p.xy - v.joint.xy;
    }
    return out;
}

// Specialize the fragment pipelines when the renderer builds the table.
override MOBILE_OBSERVATORY: bool = false;

fn eighth_power(x: f32) -> f32 {
    let squared = x*x;
    let fourth = squared*squared;
    return fourth*fourth;
}

fn fleck(p: vec2<f32>) -> f32 {
    var v = fract(p.xyx * vec3<f32>(0.1031,0.1030,0.0973));
    v += dot(v,v.yzx+33.33);
    return fract((v.x+v.y)*v.z);
}

fn mottling(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = smoothstep(vec2<f32>(0.),vec2<f32>(1.),fract(p));
    return mix(mix(fleck(i),fleck(i+vec2<f32>(1,0)),f.x),
        mix(fleck(i+vec2<f32>(0,1)),fleck(i+1.),f.x),f.y);
}

fn line_at(d: f32, width: f32, pixel: f32) -> f32 {
    return 1.0-smoothstep(max(0.,width-pixel*0.5),width+pixel*0.7,abs(d));
}

// A sunburst brushing catches the softbox in two opposing fans. Filter
// the fine radial cuts near the centre, where a pixel spans many grooves.
fn brushed_steel(p: vec2<f32>, pixel: f32, grain: f32) -> vec3<f32> {
    let distance = length(p);
    let radial = p / max(distance,1.);
    let sheen = abs(dot(radial,vec2<f32>(-0.820,0.572)));
    let bounce = abs(dot(radial,vec2<f32>(0.572,0.820)));
    let lathe = 0.022*cos(distance*2.7)*(1.-smoothstep(0.6,1.2,pixel));
    if (MOBILE_OBSERVATORY) {
        // Keep the two directional highlights and the concentric machining marks.
        let rim = eighth_power(bounce);
        let polish = 0.046 + smoothstep(9.,135.,distance) *
            (0.055*eighth_power(sheen)*sheen*sheen+0.025*rim*rim);
        return vec3<f32>(0.92,0.97,1.)*polish*(1.+0.10*grain+lathe);
    }
    let angle = atan2(p.y,p.x);
    let grain_scale = distance / pixel;
    let brush = (mottling(vec2<f32>(angle*152.,distance*0.019))-0.5)
        * smoothstep(85.,240.,grain_scale)
        + (mottling(vec2<f32>(angle*388.,distance*0.033))-0.5)
        * smoothstep(260.,570.,grain_scale);
    let polish = 0.046 + smoothstep(9.,135.,distance) *
        (0.055*pow(sheen,10.)+0.025*pow(bounce,18.)+0.011*pow(sheen,68.));
    return vec3<f32>(0.92,0.97,1.)*polish*(1.+0.16*brush+0.10*grain+lathe);
}

// The dial has a fine silver minute track around each winding wheel.
fn dial(local: vec2<f32>, pixel: f32, grain: f32, leaf: bool) -> vec3<f32> {
    // Only the fixed plate grows between the two openings. Keep its grain at
    // the same pitch and measure the engraving from the nearer wheel.
    let shared_bay = lit.wheels.w > 0. && local.x < 0.;
    let bay_half = select(lit.upper.w, lit.wheels.w, shared_bay);
    let corner = select(bay_half, 48., shared_bay);
    let straight = bay_half - corner;
    let p = vec2<f32>(abs(local.x)-select(lit.wheels.x,0.,leaf),local.y);
    let q = vec2<f32>(max(360.+corner-p.x,0.),max(abs(p.y)-straight,0.));
    let r = length(q);
    let a = atan2(q.y,q.x);
    let edge = 1.-smoothstep(corner,corner+112.,r);
    let body = brushed_steel(local,pixel,grain);
    // A burnished line in the fixed deck marks the slot. The minute
    // marks travel with the moving leaf.
    let slot = vec2<f32>(p.x-316.,abs(p.y)-bay_half);
    let rail = (line_at(slot.y-3.,0.55,pixel)+0.45*line_at(slot.y-6.,0.32,pixel))
        *smoothstep(-2.,26.,slot.x);
    let corner_stud = abs(slot.x-4.)+abs(slot.y-4.);
    let stud = line_at(corner_stud-5.,0.6,pixel)+0.76*line_at(corner_stud,2.5,pixel);
    let fan = abs(slot.x+3.)+abs(slot.y-3.);
    let scroll = line_at(fan-18.,0.46,pixel)+0.58*line_at(fan-22.,0.34,pixel);
    let turn = smoothstep(0.,4.,max(-slot.x,slot.y))*smoothstep(-5.,1.,slot.y-slot.x+14.);
    let seam = line_at(p.x-315.,0.55,pixel)*(1.-smoothstep(bay_half-12.,bay_half+2.,abs(p.y)));
    let silver = vec3<f32>(0.31,0.33,0.35)*(0.72+grain*0.15+0.21*cos(a*5.));
    if (!leaf) {
        let frame = 0.48*rail+0.72*stud+0.35*scroll*turn;
        return body*(1.-0.14*edge-0.36*seam)+silver*frame;
    }
    let arc = line_at(r-corner-4.,0.55,pixel)+0.52*line_at(r-corner-15.,0.35,pixel);
    let index = round(a*60./6.2831853);
    let major = index % 5. == 0.;
    let tick_mask = smoothstep(0.,2.,q.x)*select(1.,smoothstep(0.,2.,q.y),shared_bay);
    let tick = line_at((a-index*6.2831853/60.)*r,select(0.38,0.85,major),pixel)
        *smoothstep(corner+5.,corner+6.,r)
        *(1.-smoothstep(corner+select(9.,12.,major),corner+select(10.,13.,major),r))
        *tick_mask;
    let color = body*(0.68+0.32*smoothstep(corner,corner+47.,r));
    return color + silver*(0.47*arc+select(0.43,0.95,major)*tick);

}

// One high, broad window, with a warm bounce off the bench. These lights
// stay still while bevels and jewel facets turn under them.
fn room(ray: vec3<f32>) -> vec3<f32> {
    let high = max(0.,dot(ray,normalize(vec3<f32>(-0.58,0.62,0.66))));
    let rim = max(0.,dot(ray,normalize(vec3<f32>(0.9,-0.33,0.31))));
    return vec3<f32>(0.105,0.10,0.16)+vec3<f32>(1.6,1.88,2.1)*pow(high,10.)
        +vec3<f32>(1.8,0.91,0.42)*pow(rim,18.);
}

// A rough microfacet reflection of the key light.
fn specular(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, rough: f32, f0: vec3<f32>) -> vec3<f32> {
    let h = normalize(l+v);
    let nh = max(0.,dot(n,h));
    let nv = max(0.01,dot(n,v));
    let nl = max(0.,dot(n,l));
    let a2 = rough*rough*rough*rough;
    let d = nh*nh*(a2-1.)+1.;
    let g = nl*sqrt(nv*nv*(1.-a2)+a2)+nv*sqrt(nl*nl*(1.-a2)+a2);
    let fresnel = f0+(1.-f0)*pow(1.-clamp(dot(v,h),0.,1.),5.);
    return fresnel * (nl*a2 / max(0.0001,6.2831853*d*d*g));
}

fn metalwork(input: SurfacePoint, v: vec3<f32>, l: vec3<f32>, grain: f32, pixel: f32) -> vec3<f32> {
    let k = input.kind;
    let p = input.local;
    let world = input.point.xy/lit.shade.y;
    let shared_bay = lit.wheels.w > 0. && world.x < 0.;
    let bay_y = select(world.y, max(abs(world.y)-(lit.wheels.w-80.),0.)*sign(world.y), shared_bay);
    let q = vec2<f32>(abs(world.x)-458.-lit.wheels.x,bay_y);
    let plate_radius = length(q);
    let axle_radius = length(input.radial);
    let r = select(plate_radius,axle_radius,world.y > lit.upper.w+2.);
    var aged = mottling(p*0.066);
    if (MOBILE_OBSERVATORY) {
        // The broad oxidation pattern uses the average of the fine mottling.
        aged += 0.19;
    } else {
        aged += 0.38*mottling(p*0.48);
    }
    let brush = sin(3.3*axle_radius+0.5*grain)*(1.-smoothstep(0.5,1.,pixel));
    var metal = vec3<f32>(0.58,0.272,0.076);
    var rough = 0.39;
    switch k {
        case 2u: { metal = vec3<f32>(0.93,0.614,0.23); rough = 0.31; }
        case 3u: { metal = vec3<f32>(0.22,0.088,0.036); rough = 0.5; }
        case 4u: { metal = vec3<f32>(0.163,0.17,0.18); rough = 0.34; }
        case 5u: { metal = vec3<f32>(0.28,0.08,0.60); rough = 0.21; }
        case 6u: {
            // Circular tooling on the dark back plate catches the window.
            let grooves = 0.14*cos(r*0.46) + 0.085*brush;
            var sheen: f32;
            if (MOBILE_OBSERVATORY) {
                // Project the plate's radial direction onto the window's axis.
                let alignment = dot(q,vec2<f32>(0.667463,-0.744643))/max(plate_radius,0.001);
                sheen = eighth_power(alignment);
            } else {
                let a = atan2(q.y,q.x);
                sheen = pow(abs(cos(a+0.84)),8.);
            }
            return vec3<f32>(0.009,0.011,0.013)*(0.71+0.28*aged+grooves+0.65*sheen);
        }
        default: {}
    }
    let n = normalize(input.normal);
    let reflected = reflect(-v,n);
    let oxidation = smoothstep(0.76,1.26,aged);
    let finish = metal*(1.0+grain*0.12+brush*0.095-oxidation*0.46);
    let depth = (lit.shade.w-input.point.z)/min(1.,lit.shade.y);
    let occlusion = (1.-0.45*smoothstep(8.,34.,depth))*(1.-0.45*smoothstep(85.,124.,r));
    var color = finish*(room(reflected)+0.32*max(dot(n,l),0.))*occlusion;
    color += 0.28*specular(n,v,l,rough,finish);
    // The machining runs around each axle. A broad highlight follows
    // the radial cuts facing the window as spokes pass through the light.
    let radial = input.radial/max(axle_radius,1.);
    let alignment = min(abs(dot(radial,normalize(v.xy+vec2<f32>(-0.58,0.62)))),1.);
    var sheen: f32;
    if (MOBILE_OBSERVATORY) {
        let squared = alignment*alignment;
        sheen = eighth_power(alignment)*squared*squared;
    } else {
        sheen = pow(alignment,12.);
    }
    sheen *= max(n.z,0.);
    color += finish*(0.76*sheen+0.36*(1.-n.z))*occlusion;
    if (k == 4u) {
        color += vec3<f32>(0.045,0.051,0.057)*occlusion;
    }
    if (k == 5u) {
        let shine = pow(max(0.,dot(reflected,normalize(vec3<f32>(-0.22,0.55,0.83)))),52.);
        color += vec3<f32>(0.11,0.032,0.26)+vec3<f32>(1.,0.8,0.6)*shine;
    }
    return color;
}

@fragment
fn instrument_fragment(input: SurfacePoint) -> @location(0) vec4<f32> {
    let shadow = lit_by_key(lit.light_view_projection * vec4<f32>(input.point,1.));
    return instrument_color(input, shadow);
}

// Baseline draws contact shadows over the glass in the same pass as the cards.
@fragment
fn instrument_baseline(input: SurfacePoint) -> @location(0) vec4<f32> {
    return instrument_color(input, 1.);
}

fn instrument_color(input: SurfacePoint, shadow: f32) -> vec4<f32> {
    let p = input.point.xy / lit.shade.y;
    // A horizontal pixel spans two divided by the target width in clip space.
    // Project it onto the dial at this depth so the grain filter stays stable
    // even when neighbouring fragments round their positions differently.
    let pixel = max(0.23,2. / (input.clip.w*u.target_size.x*abs(u.view_projection[0].x)*lit.shade.y));
    let grain = fleck(floor(input.local*1.9))-0.5;
    let v = normalize(lit.eye.xyz-input.point);
    let l = normalize(lit.key.xyz);
    let top = input.point.y/lit.shade.z;
    let pool = vec2<f32>(p.x/(515.+lit.wheels.x)+0.52,top-0.53);
    let window = exp(-dot(pool,pool)*1.36);
    let falloff = 1.-0.38*smoothstep(0.36,1.42,length(vec2<f32>(p.x/(515.+lit.wheels.x),top)));
    let light = (vec3<f32>(0.84,0.86,0.88)+vec3<f32>(0.75,0.74,0.73)*window)*falloff;
    var base: vec3<f32>;
    if (input.kind == 0u || input.kind == 7u) {
        let leaf = input.kind == 7u;
        base = dial(select(p,input.local,leaf),pixel,grain,leaf);
        // A recessed silver thread separates opponents and follows the gaps
        // between adjacent seats in each row of a multiplayer table.
        let gaps = select(lit.gaps.xy,lit.gaps.zw,p.y>0.);
        let dx = abs(input.point.xx-gaps)/lit.shade.y;
        let d = min(abs(p.y),min(dx.x,dx.y));
        let fade = 1.-smoothstep(270.,316.,abs(p.x)-lit.wheels.x);
        let groove = line_at(d,2.8,pixel);
        let thread = line_at(d,0.55,pixel);
        base = base*(1.-0.46*groove*fade)+vec3<f32>(0.12,0.13,0.14)*thread*fade;
    } else {
        base = metalwork(input,v,l,grain,pixel);
    }
    var color = base*light*shadow*shadow;
    if (lit.flash.w > 0.) {
        let delta = lit.flash.xyz + vec3<f32>(0.,0.,32.) - input.point;
        let direction = normalize(delta);
        let bounce = base + 0.16*specular(normalize(input.normal),v,direction,0.53,base);
        color += bounce*lit.flash_color.rgb*(lit.flash.w*2700./(1800.+dot(delta,delta)));
    }
    return vec4<f32>(pow(color/(1.+color),vec3<f32>(1./2.2)),1.);
}

// The cover transmits the movement below. It catches a broad reflection
// of the fixed window and a soft, displaced outline under a lifted card.
@fragment
fn crystal_fragment(input: SurfacePoint) -> @location(0) vec4<f32> {
    let p = input.point;
    let v = normalize(lit.eye.xyz-p);
    let slope = p.x/(lit.shade.y*(515.+lit.wheels.x)) - 0.37*p.y/lit.shade.z;
    let band = (slope+0.92)*5.;
    let rim = abs(band-1.65)*2.;
    let grazing = 1.-max(0.,v.z);
    var glint: f32;
    var fresnel: f32;
    if (MOBILE_OBSERVATORY) {
        glint = rim*rim;
        fresnel = grazing*grazing*grazing;
    } else {
        glint = pow(rim,2.);
        fresnel = pow(grazing,3.);
    }
    let reflected = 0.012+0.052*(exp(-band*band)+0.24*exp(-glint))+0.10*fresnel;
    let window = vec4<f32>(vec3<f32>(0.94,0.97,1.)*reflected,reflected);
    if (lit.across.w <= 0.) {
        return window;
    }
    let ray = vec3<f32>(-v.xy,v.z);
    let normal = normalize(cross(lit.across.xyz,lit.along.xyz));
    let t = dot(lit.held.xyz-p,normal)/max(dot(ray,normal),0.05);
    let hit = p+ray*t-lit.held.xyz;
    let uv = vec2<f32>(dot(hit,lit.across.xyz),dot(hit,lit.along.xyz));
    let d = max(abs(uv.x),abs(uv.y))-0.5;
    let fade = lit.held.w*exp(-max(0.,t)/140.);
    let edge = exp(-abs(d)*14.)*fade;
    let opacity = 0.17*fade*(1.-smoothstep(-0.14,0.13,d));
    return window + vec4<f32>(vec3<f32>(0.12,0.13,0.14)*edge,opacity);
}
