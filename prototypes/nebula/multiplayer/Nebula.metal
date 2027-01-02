#include <metal_stdlib>
using namespace metal;

struct Frame {
    float4 box;       // Center and size in the original screen.
    float4 screen;    // Texture size, panel mode and horizontal scale.
    float4 view;      // Time, style, hover strength and hold strength.
    float4 finish;    // Effect strength and corner radius in button heights.
    float4 cursor;    // Pointer in local coordinates, scale, points per pixel.
    float4 event[4];  // Center of each wave in button heights, age, reserved.
};
struct Vary { float4 position [[position]]; float2 uv; };
vertex Vary screen(uint v [[vertex_id]]) {
    float2 uv = float2((v << 1) & 2, v & 2);
    return { float4(uv * float2(2,-2) + float2(-1,1),0,1), uv };
}

constant float PI = 3.14159265;

constant float3 ice = float3(.43,.71,1.);
constant float3 lilac = float3(.76,.56,1.);
constant float3 rose = float3(1.,.38,.76);
constant float3 honey = float3(1.,.735,.39);

float sq(float v) { return v*v; }
float bell(float v) { return exp2(-v*v); }
float fade(float a, float b, float x) { return 1.-smoothstep(a,b,x); }
float2 rot(float2 p,float a) {
    float s=sin(a), c=cos(a);
    return float2(p.x*c-p.y*s,p.x*s+p.y*c);
}
float hash(float2 p) {
    float3 q=fract(p.xyx*float3(.1031,.1030,.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
float3 rand3(float2 p) {
    float3 q=fract(p.xyx*float3(.1031,.1030,.0973));
    q+=dot(q,q.yxz+33.33);
    return fract((q.xxy+q.yzz)*q.zyx);
}
constexpr sampler linearRepeat(coord::normalized,address::repeat,filter::linear);
constexpr sampler linearClamp(coord::normalized,address::clamp_to_edge,filter::linear);
// Integrate the footprint of a display pixel over the lettering and the
// full-resolution screen. The comparison can be a third of native size.
float4 sampleUI(texture2d<float> t, float2 q, float footprint) {
    if(footprint<=1.07) return t.sample(linearClamp,q,level(0));
    int taps=min(6,int(ceil(footprint*.6)));
    taps=max(2,taps);
    float2 step=float2(footprint)/(float(taps)*float2(t.get_width(),t.get_height()));
    float4 value=0.;
    for(int y=0;y<taps;y++) {
        for(int x=0;x<taps;x++) {
            float2 offset=(float2(x,y)-float(taps-1)*.5)*step;
            value+=t.sample(linearClamp,q+offset,level(0));
        }
    }
    return value/float(taps*taps);
}
typedef texture2d<float> Noise;
float noise(Noise tex, float2 p) {
    float2 f=fract(p);
    return tex.sample(linearRepeat,(floor(p)+f*f*(3.-2.*f)+.5)/512.,level(0)).r;
}
float fbm(Noise tex,float2 p,int oct=6) {
    float sum=0., a=.5;
    for (int i=0; i<oct; i++) {
        sum+=a*noise(tex,p);
        p=float2(1.79*p.x-1.027*p.y,1.027*p.x+1.79*p.y)+19.7;
        a*=.51;
    }
    return sum;
}

// Individual stars move through the same field as the clouds. The three
// scales of light give the brightest stars a core, a halo and diffraction.
float3 flare(float2 p,float r, float3 tint) {
    p/=r;
    float d=length(p);
    float spikes=bell(p.x*1.5/(.28+bell(p.y)))*exp2(-abs(p.y)*.35)
               +bell(p.y*1.7/(.24+bell(p.x)))*exp2(-abs(p.x)*.31);
    return (.48*bell(d*.21)+.54*spikes)*tint + 1.2*bell(d*1.14);
}
float3 lightField(float2 p, float density, float radius, float time, float shine, float aa) {
    float2 g=p*density;
    float3 rnd=rand3(floor(g));
    float2 c=fract(g)-.128-.744*rnd.xy;
    float d2=dot(c,c);
    float b=sq(sq(rnd.z));
    float twinkle=1.+.34*sin(6.28*rnd.x+(1.25+2.*rnd.y)*time);
    float r=radius*(.34+.84*b);
    float w=r*r+.26*sq(aa*density);
    float key=r*r/w*exp2(-d2/w);
    float halo=exp2(-d2/(.0001+19.*r*r));
    float l=(.09+1.22*b)*twinkle*(key+.094*halo);
    float3 tint=mix(float3(1,.64,.94),float3(.55,.8,1),rnd.y)+.26*rnd.z;
    if (rnd.z>.956 && shine>0.) {
        float2 q=c/(r*.79);
        float crossLight=(bell(q.x*.9)*exp2(-abs(q.y)*.49)+bell(q.y*1.18)*exp2(-abs(q.x)*.39));
        l+=shine*crossLight*twinkle*fade(.11,.19,sqrt(d2));
    }
    return tint*l;
}

// The night sky is sampled in displaced coordinates. Light from the rim
// is added afterwards so the wave reads as refraction inside the glass.
float3 nebula(Noise tex,float2 p,int style,float time, float aa,float span) {
    float2 uv=p/float2(span,1.);
    float3 col;
    float2 flow;
    float3 stars;
    if (style==0) {
        // Wisps of violet dust wrap around a broad vein of light.
        float2 q=p+float2(-time*.045,.025*sin(.51*time));
        float2 v=rot(q,.31);
        v.y+=.14*sin(q.x*2.7+time*.31)+.075*cos(q.x*5.1+.28*time);
        float f=fbm(tex,v*float2(1.36,2.24)+float2(4.32,.038*time),6);
        float n=fbm(tex,v*float2(2.05,3.42)+float2(2.,3.)-1.96*f,7);
        float detail=fbm(tex,v*10.+n*3.,5);
        float gas=.48*f+.52*n+.22*(detail-.5);
        float band=p.y+.17*uv.x+.095*sin(q.x*2.9)-.065*cos(q.x*4.3)+.64*(f-.5);
        float lobe=bell(band*3.8);
        float haze=bell((band+.14)*1.9);
        float veil=smoothstep(.24,.76,gas)*(.37+haze);
        float hot=smoothstep(.36,.81,gas+.065*detail)*lobe;
        float cool=smoothstep(-1.5,1.2,p.x+.9*sin(v.y*9.));
        col=float3(.118,.041,.286)+float3(.18,.036,.35)*haze;
        col+=mix(float3(.21,.055,.39),float3(.052,.15,.46),cool)*veil;
        col+=mix(float3(.49,.139,.38),float3(.26,.14,.55),cool)*lobe*(.12+n);
        col+=mix(float3(1.,.53,.62),float3(.60,.69,1.),cool)*hot;
        col+=float3(.37,.109,.32)*bell((band-.18)*18.)*sq(detail)*n;
        col-=float3(.175,.15,.205)*smoothstep(.56,.75,f+.06*detail);
        flow=q;
        stars=lightField(flow*1.03,25.,.062,time,0.,aa)*.59;
        stars+=lightField(p-float2(.108*time,.046*sin(.4*time)),10.,.041,time,.34,aa)*.89;
        stars+=lightField(p-float2(.187*time,-time*.017)+4.12,4.55,.028,time,.73,aa);
    } else if(style==1) {
        // A tilted accretion disc and its faint secondary image curve
        // around the limb of a dark body.
        float2 h=p-float2(-1.29*span+.034*cos(.55*time),-.005+.035*sin(.58*time));
        float2 g=rot(h,.19+.05*cos(time*.4));
        float r=length(g);
        float2 v=rot(g,-.28*time-.28/(r+.105));
        float2 q=p+float2(7.3,.012*time)+.13*v/(r+.24);
        float n=fbm(tex,q*float2(1.04,2.27)+.17*sin(time*.3),6);
        float f=fbm(tex,q*float2(2.47,3.5)+1.6*n,6);
        float cloud=smoothstep(.20,.87,.62*f+.38*n);
        float core=bell((p.y-.12*sin(p.x*2.2-.29*time)+.42*(f-.5))*2.95);
        col=float3(.095,.027,.205)+float3(.30,.076,.53)*cloud;
        col+=float3(.19,.058,.32)*core + float3(.24,.057,.22)*sq(f)*core;
        col+=float3(.45,.081,.24)*bell((uv.x-1.66)*1.9)*sq(n);
        float2 torus=float2(g.x,g.y*4.4);
        float a=length(torus);
        float dust=fbm(tex,v*float2(4.,12.)+a*4.,4);
        float ring=bell((r-.206)*29.);
        float thin=bell((r-.204)*128.);
        float arc=bell((a-.346)*8.3);
        float trail=bell((g.y-.023*cos(g.x*2.+1.))*32.)*bell(g.x*.94);
        float orb=fade(.191,.209,r);
        col=mix(col,float3(.049,.009,.098)+float3(.168,.031,.147)*powr(min(1.,r*5.),5.),orb);
        col+=float3(.61,.131,.35)*bell((r-.223)*7.2)*(1.-orb);
        col+=float3(1.,.62,.32)*(ring*.60+thin*.84+arc*(.39+.56*dust))*(1.-.93*orb);
        col+=float3(1.,.53,.31)*trail*(.48+.87*dust)*(1.-.91*orb);
        col+=float3(1.,.48,.31)*bell(g.y*9.)*bell(g.x*.7)*(.28+dust)*(.93-.85*orb);
        flow=rot(h,-.048*time/(.59+r)+.026/(r+.03))+9.;
        stars=lightField(flow,23.,.057,time,0.,aa)*.81;
        stars+=lightField(rot(h,-time*.106)+.49,9.,.036,time,.54,aa);
        stars+=lightField(rot(h,-time*.18)+.65,3.44,.023,time,.86,aa);
        stars*=1.-.95*orb;
    } else {
        // Narrow, flickering strands with a slower blue aurora behind them.
        float2 q=p+float2(time*.087,5.);
        float f=fbm(tex,q*float2(1.4,2.05)+float2(.21,1.1),6);
        float n=fbm(tex,q*float2(2.07,3.1)+f*1.73,6);
        float y=p.y-.225*sin(p.x*2.2+time*.45)-.07*sin(p.x*3.2-time*.68)+.35*(f-.5);
        float bright=bell(y*4.3)*(.18+.94*n);
        float c=smoothstep(-.96,.64,sin(q.x*2.3-p.y*2.));
        col=float3(.076,.052,.295)+float3(.30,.068,.48)*smoothstep(.11,.82,n+.13*f);
        col+=mix(float3(.27,.034,.40),float3(.05,.081,.46),c)*bell((y+.15)*3.2);
        col+=mix(float3(.36,.124,.47),float3(.045,.39,.53),c)*bright;
        float sweep=0.;
        for (int j=0; j<4; j++) {
            float i=float(j);
            float s=p.y-.29*sin(p.x*(1.8+i*.16)+time*.61+i*.47)+.046*i-.074;
            s+=.035*sin(p.x*5.7-time*.65+i*.36)+.051*(f-.5);
            sweep+=bell(s*(103.-13.*i))*.42+bell(s*24.)*.24;
        }
        col+=mix(float3(.64,.25,.85),float3(.26,.76,.96),c)*sweep*(.19+.84*sq(n));
        flow=p+float2(time*.15+3.,.17*y);
        stars=lightField(q,25.,.057,time,0.,aa)*.81;
        stars+=lightField(flow,9.,.041,time,.5,aa);
        stars+=lightField((p+float2(time*.27,.10*y))*float2(.86,1.),3.9,.024,time,.84,aa);
    }
    float clear=smoothstep(.24,1.14,abs(uv.x)+.3*abs(uv.y));
    col=mix(col*float3(.54,.43,.65),col,.14+.86*clear);
    return col+(.15+.9*clear)*stars;
}

struct Lens {
    float2 delta;
    float3 light;
    float compression;
    float flash;
};

void disturb(thread Lens &lens, float2 q, float age, int style) {
    if(age<0. || age>2.25) return;
    float d=length(q);
    float2 n=q/(d+.0001);
    float gate=smoothstep(0.,.055,age);
    float life=gate*fade(.5,1.98,age);
    float wake=gate*exp2(-age*2.55);
    float bloom=bell(d/(.19+.48*age))*exp2(-age*9.5);
    float spark=bell((age-.065)*13.);
    float3 tint=style==2?ice:(style==1?honey:lilac);
    lens.light+=tint*(bloom*(style==1?.34:.57)+bell(d*2.3)*wake*.23);
    lens.light+=flare(q,.016+.018*spark,tint)*spark*.78;
    lens.flash+=gate*exp2(-age*4.);
    if (style==1) {
        // Inverse mapping pulls the stars toward the press before release.
        float k=gate*bell((age-.24)*3.34);
        float pull=bell(1.28*d)*k;
        lens.delta+=rot(q,-1.25*pull)*(1.+.59*pull)-q;
        float2 axis=rot(n,9.*age+d*7.5);
        float arcs=bell((d-.207-.039*axis.x*axis.y)*39.);
        lens.light+=(rose*.27+honey*.38)*pull*arcs*(.28+axis.y*axis.y);
        lens.compression+=.43*bell(d*6.4)*pull;
    }
    for(int i=0; i<(style==2?2:1); i++) {
        float t=age-float(i)*.173;
        if(t<0.) continue;
        float velocity=style==0?2.15:(style==1?2.41:3.86);
        float front=.025+velocity*t*(1.10-.14*min(2.,t));
        if(style==1) front=.04+2.9*max(0.,t-.151)+.105*smoothstep(0.,.17,t);
        float width=(style==0?.158:(style==1?.13:.088))+.032*front;
        float phase=(d-front)/width;
        float weight=life*exp2(-.43*front)*(1.-.36*float(i))*smoothstep(0.,.05,t);
        float2 dir=n;
        if(style==1) dir=rot(n,.66);
        float slope=sin(2.65*phase-.35)*bell(phase*.94);
        lens.delta+=dir*width*1.09*slope*weight;
        float arc=bell(phase*3.3)+.48*bell((phase+.7)*5.6);
        float glint=bell((phase-.09)*15.)+.45*bell((phase+.54)*13.);
        float3 frontTint=mix(tint,float3(.94,.78,1.),saturate(.46+.53*n.y+.23*n.x));
        float3 aft=style==2?lilac:(style==1?rose:ice);
        lens.light+=weight*(frontTint*(.42*arc+.34*glint)+aft*.35*bell((phase-.47)*3.7));
        lens.compression+=weight*(.43*bell((phase+.37)*3.48)-.22*bell((phase-.24)*2.));
    }
}

float roundBox(float2 p, float2 extent, float r) {
    float2 w=abs(p)-extent+r;
    return length(max(w,0.))+min(0.,max(w.x,w.y))-r;
}
float profile(float2 p, float halfW, int style, float radius) {
    if(radius>0.) return roundBox(p,float2(halfW,.5),radius);
    float2 q=abs(p)-float2(halfW,.5);
    if(style==1) {
        float2 w=float2(q.x,q.y)+.059;
        return max(max(w.x,w.y),dot(w,float2(.7071))+.116)-.059;
    }
    float curve=.047;
    float2 a=q+curve;
    float2 bevel=normalize(float2(1.,.7));
    // Round the four long chamfers and the two tips.
    float side=dot(a,bevel)+.453*bevel.y;
    float d=max(a.y,side);
    float t=clamp(.5+.5*(a.y-side)/curve,0.,1.);
    return d+curve*sq(min(t,1.-t))-curve;
}
fragment float4 button(Vary v [[stage_in]], constant Frame &u [[buffer(0)]],
                       Noise tex [[texture(0)]], texture2d<float> label [[texture(1)]]) {
    float time=u.view.x;
    int style=int(u.view.y);
    float hover=u.view.z, held=u.view.w;
    float halfW=.5*u.box.z/u.box.w;
    float scale=u.cursor.z;
    float aa=u.cursor.w/(scale*u.box.w);
    float span=u.screen.w;
    float2 p=(v.uv*u.screen.xy-u.box.xy)/(scale*u.box.w);
    float d=profile(p,halfW,style,u.finish.y);
    float energy=u.finish.x;
    float boost=2.*energy-1.;
    float2 mouse=p-u.cursor.xy;
    float3 aura=style==2?float3(.29,.26,1.):(style==1?float3(.78,.24,.81):float3(.66,.22,1.));
    float3 metal=style==0?float3(.84,.75,1.):(style==1?float3(1.,.727,.397):float3(.56,.78,1.));
    float pulse=.53+.47*sin(.95*time+style*2.08);
    float highlight=hover*bell(length(mouse)*1.9);
    Lens lens={float2(0.),float3(0.),0.,0.};
    for (int i=0;i<4;i++) disturb(lens,p-u.event[i].xy,u.event[i].z,style);
    float light=saturate(hover*.58+lens.flash+.26*pulse);
    float glow=(.116+.239*light)*bell(max(d,0.)*4.2)+.30*bell(max(d,0.)*19.);
    float alpha=fade(.1,.51,d);
    float3 outer=aura*glow*energy;
    float shadow=fade(-.2,.30,d-.14*p.y-.04)*.79;
    float4 result=float4(outer*.87,shadow)*alpha;
    if (d<aa*1.5) {
        float2 bend=lens.delta+mouse*bell(length(mouse)*2.1)*(.055*hover+.61*held);
        float2 coord=p+bend*mix(.68,1.,boost);
        float3 col=nebula(tex,coord,style,time,aa,span);
        col*=float3(.87,.83,.93);
        // A shoulder on bright values keeps detail in a hot gas filament.
        float3 peak=max(col-.75,0.);
        col=min(col,.75)+peak/(1.+peak*2.1);
        col=col*(1.-lens.compression)+lens.light*(1.-.66*bell(p.x*1.24/span));
        col+=aura*(.13*highlight+.11*hover)+float3(.59,.39,1.)*.045*pulse;
        col+=flare(coord-float2(1.46*span+.14*sin(time*.69),-.16+.088*cos(time*.57)),.013,metal)*(.86+.39*pulse);
        if(style!=1) col+=flare(coord-float2(-1.28*span+.1*cos(.6*time),.135+.14*sin(.46*time)),.015,metal)*(1.26-.55*pulse);
        float3 highlights=max(col-.84,0.);
        col=min(col,.84)+highlights/(1.+highlights*3.7);
        float center=bell(p.x*1.72/span)*bell((p.y-.015)*3.02);
        col=mix(col,min(col,float3(.31,.105,.54)),center*.89);
        col*=1.-.17*center;
        // Reduce contrast against a violet base. Stars keep their positions,
        // so changing the setting on a paused frame gives a direct comparison.
        float3 base=float3(.205,.094,.39)+float3(.078,.038,.118)*(.5-p.y);
        float star=smoothstep(.61,1.,min(col.r,min(col.g,col.b)));
        col=mix(base,col,energy+.20*star*(1.-boost));

        // One antialiased stroke follows the same contour as the fill.
        // Its width stays legible even in the reduced desktop layout.
        float depth=-d;
        float width=max(.016,.97*aa);
        float3 lineColor=style==0?float3(.59,.413,.905):
                         (style==1?float3(.831,.572,.42):float3(.42,.587,.93));
        float3 rim=mix(lineColor,metal,boost)*(.87-.255*p.y+.085*hover);
        rim+=metal*boost*(.096*bell((p.x-1.36*sin(.43*time)+.4*p.y)*3.6));
        col*=1.-.22*bell(depth*10.);
        col=mix(col,rim,fade(width-.54*aa,width+.54*aa,depth));
        col+=.007*(hash(floor(v.position.xy))-.5);
        float2 tc=p/float2(3.36,.82)+.5;
        float4 ink=0.;
        if(all(tc>0.) && all(tc<1.)) ink=sampleUI(label,tc,400.*aa);
        col=col*(1.-ink.a)+ink.rgb;
        result=mix(result,float4(col,1.),fade(-aa*.56,aa*.56,d));
    }
    return result;
}


// Draw the unmodified screen underneath the live Metal control. In the
// original view, every pixel comes from the reference. For the live views
// the panel beneath the new corners is shaded from the adjacent surface.
fragment float4 scene(Vary v [[stage_in]],constant Frame &u [[buffer(0)]],
                      texture2d<float> source [[texture(0)]]) {
    float4 pixel=sampleUI(source,v.uv,u.cursor.w);
    if(u.view.y<0. || u.screen.z==0.) return pixel;
    float2 c=u.box.xy/u.screen.xy;
    float2 unit=u.box.w/u.screen.xy;
    float2 local=(v.uv-c)/unit;
    float halfW=.5*u.box.z/u.box.w;
    float d=roundBox(local,float2(halfW,.5),.213);
    if(d<.39 && u.screen.z==1.) {
        float4 above=source.sample(linearClamp,float2(v.uv.x,c.y-.83*unit.y));
        float4 below=source.sample(linearClamp,float2(v.uv.x,c.y+.91*unit.y));
        float4 surface=mix(above,below,saturate((local.y+.83)/1.74));
        pixel=mix(surface,pixel,smoothstep(.09,.39,d));
    }
    if(d<.44 && u.screen.z==2.) {
        // In the full desktop layout the focus halo nearly touches the
        // neighboring label. Use the panel at either side of that halo.
        float4 side=source.sample(linearClamp,float2(c.x-(halfW+.62)*unit.x,v.uv.y));
        float4 side2=source.sample(linearClamp,float2(c.x+(halfW+.62)*unit.x,v.uv.y));
        float4 flat=mix(side,side2,saturate(.5+.5*local.x/halfW));
        pixel=mix(flat,pixel,smoothstep(.23,.44,d));
    }
    return pixel;
}
float ridge(Noise tex, float x, float seed) {
    float y=0.,a=.51;
    for (int j=0;j<9;j++) {
        y+=a*(1.-abs(2.*noise(tex,float2(x,seed))-1.));
        x=x*2.113+17.83;
        a*=.503;
    }
    return y;
}
float3 peaks(Noise tex,float2 p) {
    float f=fbm(tex,p*float2(2.1,4.7)+3.4);
    float cloud=fbm(tex,p*float2(2.6,8.9)+1.87*f,7);
    float2 s=p-float2(.027,.238);
    float sun=length(s*float2(.67,1.));
    float3 sky=mix(float3(.022,.011,.077),float3(.254,.204,.507),smoothstep(-.41,.1,p.y));
    sky+=float3(.18,.098,.32)*bell((p.y-.059)*5.7);
    float2 q=rot(p,.31);
    float neb=bell((q.y+.149+.19*(f-.5))*5.);
    sky+=mix(float3(.16,.156,.43),float3(.45,.208,.53),f)*neb*smoothstep(.26,.81,cloud);
    float gas=ridge(tex,p.x*2.67+cloud*.9,148.55);
    sky+=float3(.12,.25,.37)*sq(gas)*bell((p.y+.052+sin(p.x*5.4+.62)*.09+cloud*.085)*6.1);
    sky+=float3(.68,.32,.2)*bell(sun*2.84);
    sky+=float3(.4,.363,.25)*bell(sun*6.38);
    sky+=lightField(p+float2(2.25,1.8),93.,.052,2.,.32,.00055)*.75;
    sky+=lightField(p+1.41,26.,.024,0.,.59,.00055)*1.26;
    sky+=lightField(p+3.45,8.42,.011,1.,.66,.00055);
    sky+=flare(p-float2(.461,-.177),.0022,ice)*1.36;
    sky+=flare(p-float2(-.355,-.053),.0024,float3(1.,.81,.5))*1.06;
    float2 m=p-float2(0.,-.052);
    float r=length(m);
    float moon=.219;
    float glow=bell((r-moon)*18.);
    float sunlight=bell(length(m-float2(.157,-.155))*6.8);
    sky+=float3(.42,.226,.51)*glow;
    sky+=float3(.85,.605,.38)*(bell((r-moon)*138.)+.43*glow)*(.3+sunlight);
    float3 surface=float3(.043,.025,.121)+float3(.054,.036,.125)*f;
    float l=saturate(r/moon);
    surface+=powr(l,3.1)*float3(.235,.142,.395)*(.35+cloud);
    surface+=powr(l,8.8)*float3(.45,.287,.365)*(.34+1.64*sunlight);
    sky=mix(sky,surface,fade(moon-.001,moon+.001,r));
    sky+=float3(1.,.813,.59)*bell((r-moon)*612.)*(.21+1.25*sunlight);
    sky+=float3(1.,.614,.21)*.69*bell(length(m-float2(.157,-.153))*24.);
    sky+=flare(m-float2(.157,-.153),.0046,float3(1.,.68,.41))*1.47;
    sky+=.41*float3(1.,.72,.47)*bell((m.y+.153)*373.)*bell((m.x-.157)*8.);
    // High cirrus and a peach-colored horizon between the ridges.
    float fog=fbm(tex,p*float2(4.,31.)+2.*f,7);
    float haze=bell((p.y-.191)*8.1);
    sky=mix(sky,float3(.91,.529,.558)+float3(.16,.25,.09)*fog,haze*min(1.,fog+.55));
    sky+=float3(.23,.157,.097)*bell((p.y-.194)*15.2)*bell(p.x*4.);
    float hazeLine=bell((p.y-.139+f*.061)*12.3);
    sky+=float3(.25,.163,.195)*hazeLine*smoothstep(.32,.65,fog);
    for(int layer=0;layer<5;layer++) {
        float z=float(layer);
        float x=p.x+cos(51.*z)*.07;
        float base=.192+.034*z;
        float height=ridge(tex,x*(2.85-z*.35)+z*41.,z*35.7+.37);
        float valley=smoothstep(.04,.94,abs(x));
        float slope=valley*(.28+.11*(layer%2))+.034;
        float bias=valley*(.13-.019*z);
        float edge=base-height*slope-bias;
        float dist=p.y-edge;
        float3 rock=mix(float3(.422,.254,.501),float3(.029,.026,.082),smoothstep(-.38,4.,z));
        float cloudBank=bell((p.y-base+.009)*14.);
        rock+=mix(float3(.465,.254,.15),float3(.03,.055,.152),z*.25)
             *(.21+.46*cloudBank+.31*fog)*bell(p.x*1.8);
        float outcrop=ridge(tex,p.x*7.5+dist*(p.x<0.?-2.4:2.4)+2.*z,35.71*z+.49);
        float snow=smoothstep(.58,.87,outcrop)*fade(.011,.119,dist+.048*cloud);
        rock+=float3(.32,.241,.302)*snow*(1.-.21*z);
        rock+=float3(.12,.093,.17)*(.31*outcrop+cloudBank*fog)*(.87-.12*z);
        sky=mix(sky,rock,smoothstep(-.00037,.00037,dist));
    }
    return sky;
}

float3 landscape(Noise tex,float2 uv) {
    float2 p=(uv-.5)*float2(1.6,1.);
    float horizon=.218;
    float3 c;
    if(p.y<horizon) {
        c=peaks(tex,p);
    } else {
        float d=p.y-horizon;
        float wave=fbm(tex,p*float2(11.,338.),5);
        float2 q=float2(p.x+(wave-.5)*.05,horizon-d*.89+(wave-.5)*(.026+.21*d));
        c=peaks(tex,q);
        c*=float3(.42,.43,.57)*(.75+.52*wave);
        c+=float3(.54,.28,.15)*bell(p.x*6.4/(1.+2.*d))*smoothstep(.47,.69,wave);
        c+=float3(.21,.122,.112)*bell(d*48.)*bell(p.x*2.4);
    }
    // The nearest pieces of shore frame the water.
    float f=ridge(tex,p.x*2.8,93.27);
    float coast=.405-.135*f-.183*smoothstep(.28,.8,abs(p.x));
    c=mix(c,float3(.026,.021,.061)+float3(.032,.028,.068)*f,smoothstep(-.002,.002,p.y-coast));
    float framing=smoothstep(.08,.31,uv.y)*fade(.71,1.,uv.y);
    c=mix(float3(.027,.021,.068),c,.31+.69*framing);
    c*=1.-.4*powr(abs(p.x)*1.25,2.);
    return c;
}

fragment float4 vista(Vary v [[stage_in]],Noise tex [[texture(0)]]) {
    float3 sky=landscape(tex,v.uv+float2(.21,0.));
    return float4(sky+.013*(hash(v.position.xy)-.5),1.);
}

fragment float4 sprite(Vary v [[stage_in]],texture2d<float> tex [[texture(0)]]) {
    return sampleUI(tex,v.uv,abs(dfdx(v.uv.x))*float(tex.get_width()));
}
