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

// Guilloche on the plate echoes the two apertures. The fine cuts disappear
// at a distance and the gold leaf ends well short of the middle rows.
fn dial(local: vec2<f32>, pixel: f32, grain: f32, leaf: bool) -> vec3<f32> {
    // Only the fixed plate grows between the two openings. Keep its grain at
    // the same pitch and measure the engraving from the nearer wheel.
    let p = vec2<f32>(abs(local.x)-select(lit.wheels.x,0.,leaf),local.y);
    let q = vec2<f32>(max(440.-p.x,0.),abs(p.y));
    let r = length(q);
    let a = atan2(q.y,q.x);
    let radius = lit.upper.w;
    let edge = 1.-smoothstep(radius,radius+112.,r);
    let wave = 9.*cos(32.*a);
    let lathe = cos(1.12*(r+wave))*cos(1.12*(r-wave));
    let cloud = mottling(local*0.008) + 0.52*mottling(local*0.035)+0.23*mottling(local*0.14)-0.875;
    let silk = 0.5+0.5*cos(0.8*p.y+sin(local.x*0.07)*1.6);
    let enamel = mix(vec3<f32>(0.019,0.016,0.042),vec3<f32>(0.058,0.036,0.112),
        clamp(0.38+cloud*0.58+0.27*sin(0.006*local.x+0.004*p.y),0.,1.));
    let engraving = (0.045+0.22*edge)*lathe*(1.-smoothstep(0.72,1.55,pixel));
    let body = enamel*(0.97+0.21*grain+0.35*cloud+engraving+0.044*silk);
    // A burnished line in the fixed deck marks the slot. The nested
    // arcs and the lozenges are cut into the moving leaf itself.
    let slot = vec2<f32>(p.x-316.,abs(p.y)-radius);
    let rail = (line_at(slot.y-3.,0.55,pixel)+0.45*line_at(slot.y-6.,0.32,pixel))
        *smoothstep(-2.,26.,slot.x);
    let corner = abs(slot.x-4.)+abs(slot.y-4.);
    let stud = line_at(corner-5.,0.6,pixel)+0.76*line_at(corner,2.5,pixel);
    let fan = abs(slot.x+3.)+abs(slot.y-3.);
    let scroll = line_at(fan-18.,0.46,pixel)+0.58*line_at(fan-22.,0.34,pixel);
    let turn = smoothstep(0.,4.,max(-slot.x,slot.y))*smoothstep(-5.,1.,slot.y-slot.x+14.);
    let seam = line_at(p.x-315.,0.55,pixel)*(1.-smoothstep(radius-12.,radius+2.,abs(p.y)));
    let gold = vec3<f32>(0.29,0.26,0.39)*(0.65+grain*0.19+0.22*cos(a*5.));
    if (!leaf) {
        let frame = 0.48*rail+0.72*stud+0.35*scroll*turn;
        return body*(1.-0.14*edge-0.36*seam)+gold*frame;
    }
    let band = radius + 13.;
    let scallop = band+3.*cos(16.*a);
    let arc = line_at(r-radius-4.,0.65,pixel)+0.55*line_at(r-radius-6.,0.32,pixel);
    let lace = line_at(r-scallop,0.38,pixel)+line_at(r-2.*band+scallop,0.38,pixel);
    let lozenge = abs(r-band)+abs(sin(a*8.))*8.;
    let leaf_gold = line_at(lozenge-3.,0.48,pixel)+0.68*line_at(lozenge,1.25,pixel);
    let color = body*(0.72+0.28*smoothstep(radius,radius+47.,r));
    return color + gold*(0.72*arc+0.24*lace+0.76*leaf_gold);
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
    let q = vec2<f32>(abs(world.x)-458.-lit.wheels.x,world.y);
    let r = select(length(q),length(input.radial),world.y > lit.upper.w+2.);
    let a = atan2(q.y,q.x);
    let aged = mottling(p*0.066)+0.38*mottling(p*0.48);
    let brush = sin(3.3*length(input.radial)+0.5*grain)*(1.-smoothstep(0.5,1.,pixel));
    var metal = vec3<f32>(0.58,0.272,0.076);
    var rough = 0.39;
    switch k {
        case 2u: { metal = vec3<f32>(0.93,0.614,0.23); rough = 0.31; }
        case 3u: { metal = vec3<f32>(0.22,0.088,0.036); rough = 0.5; }
        case 4u: { metal = vec3<f32>(0.157,0.154,0.225); rough = 0.34; }
        case 5u: { metal = vec3<f32>(0.28,0.08,0.60); rough = 0.21; }
        case 6u: {
            // Circular tooling on the dark back plate catches the window.
            let grooves = 0.14*cos(r*0.46) + 0.085*brush;
            let sheen = pow(abs(cos(a+0.84)),8.);
            return vec3<f32>(0.010,0.008,0.022)*(0.71+0.28*aged+grooves+0.65*sheen);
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
    let radial = input.radial/max(length(input.radial),1.);
    let alignment = abs(dot(radial,normalize(v.xy+vec2<f32>(-0.58,0.62))));
    let sheen = pow(min(alignment,1.),12.)*max(n.z,0.);
    color += finish*(0.76*sheen+0.36*(1.-n.z))*occlusion;
    if (k == 4u) {
        color += vec3<f32>(0.038,0.062,0.10)*occlusion;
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
    let pixel = max(0.23,fwidth(p.x));
    let grain = fleck(floor(input.local*1.9))-0.5;
    let v = normalize(lit.eye.xyz-input.point);
    let l = normalize(lit.key.xyz);
    let top = input.point.y/lit.shade.z;
    let pool = vec2<f32>(p.x/(515.+lit.wheels.x)+0.52,top-0.53);
    let window = exp(-dot(pool,pool)*1.36);
    let falloff = 1.-0.38*smoothstep(0.36,1.42,length(vec2<f32>(p.x/(515.+lit.wheels.x),top)));
    let light = (vec3<f32>(0.78,0.87,1.)+vec3<f32>(0.85,0.79,0.94)*window)*falloff;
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
        base = base*(1.-0.46*groove*fade)+vec3<f32>(0.10,0.086,0.15)*thread*fade;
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
    let glint = exp(-band*band)+0.24*exp(-pow(abs(band-1.65)*2.,2.));
    let reflected = 0.012+0.052*glint+0.10*pow(1.-max(0.,v.z),3.);
    var tint = vec3<f32>(0.83,0.76,1.)*reflected;
    var opacity = reflected;
    if (lit.across.w > 0.) {
        let ray = vec3<f32>(-v.xy,v.z);
        let normal = normalize(cross(lit.across.xyz,lit.along.xyz));
        let t = dot(lit.held.xyz-p,normal)/max(dot(ray,normal),0.05);
        let hit = p+ray*t-lit.held.xyz;
        let uv = vec2<f32>(dot(hit,lit.across.xyz),dot(hit,lit.along.xyz));
        let d = max(abs(uv.x),abs(uv.y))-0.5;
        let fade = lit.held.w*exp(-max(0.,t)/140.);
        let edge = exp(-abs(d)*14.)*fade;
        opacity += 0.17*fade*(1.-smoothstep(-0.14,0.13,d));
        tint += vec3<f32>(0.098,0.067,0.21)*edge;
    }
    return vec4<f32>(tint,opacity);
}
