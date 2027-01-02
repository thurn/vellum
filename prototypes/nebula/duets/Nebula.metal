#include <metal_stdlib>
using namespace metal;

struct Frame {
    float4 box;       // Center and size in the original screen.
    float4 options;   // Contour, glass palette, original rim, quiet mode.
    float4 screen;    // Texture size, panel mode and horizontal scale.
    float4 view;      // Time, style, hover strength and hold strength.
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

// A single optical treatment for both actions. The base is darkest under
// the type. The two colors of the ribbon alternate along its length.
struct Glass {
    float3 base, dust, warm, cool, core, rim, halo;
};

Glass companion(int palette) {
    if (palette==2) { // Aurora
        return {float3(.035,.105,.215),float3(.085,.245,.225),
                float3(.33,.22,.59),float3(.012,.56,.42),
                float3(.11,.74,.52),float3(.58,1.,.90),float3(.105,.87,.75)};
    }
    if (palette==3) { // Rose gold
        return {float3(.208,.051,.137),float3(.29,.105,.182),
                float3(.45,.085,.325),float3(.56,.278,.047),
                float3(.78,.48,.28),float3(1.,.79,.61),float3(1.,.40,.255)};
    }
    // Opal
    return {float3(.134,.093,.244),float3(.25,.205,.302),
            float3(.44,.224,.44),float3(.158,.43,.534),
            float3(.61,.50,.86),float3(.934,.844,1.),float3(.63,.476,.96)};
}

// The night sky is sampled in displaced coordinates. Light from the rim
// is added afterwards so the wave reads as refraction inside the glass.
float3 nebula(Noise tex,float2 p,int palette,float time, float aa,float span) {
    bool second=palette!=0;
    Glass g=companion(palette);
    float2 uv=p/float2(span,1.);
    float3 col;
    float2 flow;
    float3 stars;
    {
        // Narrow, flickering strands with a slower blue aurora behind them.
        float2 q=p+float2(time*.087,second?11.8:5.);
        float f=fbm(tex,q*float2(1.4,2.05)+float2(.21,1.1),6);
        float n=fbm(tex,q*float2(2.07,3.1)+f*1.73,6);
        float y=p.y-.225*sin(p.x*2.2+time*.45)-.07*sin(p.x*3.2-time*.68)+.35*(f-.5);
        float bright=bell(y*4.3)*(.18+.94*n);
        float c=smoothstep(-.96,.64,sin(q.x*2.3-p.y*2.));
        float cloud=smoothstep(.11,.82,n+.13*f);
        if(second) {
            float3 veil=mix(g.warm,g.cool,.18+.74*c);
            col=g.base+g.dust*cloud;
            col+=veil*(.51*bell((y+.15)*3.2)+.71*bright);
            col+=g.core*.22*bell((y-.105)*3.7);
        } else {
            col=float3(.076,.052,.295)+float3(.30,.068,.48)*cloud;
            col+=mix(float3(.27,.034,.40),float3(.05,.081,.46),c)*bell((y+.15)*3.2);
            col+=mix(float3(.36,.124,.47),float3(.045,.39,.53),c)*bright;
        }
        float sweep=0.;
        for (int j=0; j<4; j++) {
            float i=float(j);
            float s=p.y-.29*sin(p.x*(1.8+i*.16)+time*.61+i*.47)+.046*i-.074;
            s+=.035*sin(p.x*5.7-time*.65+i*.36)+.051*(f-.5);
            sweep+=bell(s*(103.-13.*i))*.42+bell(s*24.)*.24;
        }
        float3 ribbon=second?mix(g.core,g.rim,.28*c):mix(float3(.64,.25,.85),float3(.26,.76,.96),c);
        col+=ribbon*sweep*(.19+.84*sq(n))*(second?.79:1.);
        flow=p+float2(time*.15+3.,.17*y);
        stars=lightField(q,25.,.057,time,0.,aa)*.81;
        stars+=lightField(flow,9.,.041,time,.5,aa);
        stars+=lightField((p+float2(time*.27,.10*y))*float2(.86,1.),3.9,.024,time,.84,aa);
    }
    float clear=smoothstep(.24,1.14,abs(uv.x)+.3*abs(uv.y));
    if(second) {
        // A wide band of light at the foot of both points leaves the
        // middle dark enough for the label at any phase of the ribbon.
        col+=mix(g.cool,g.rim,.40)*(.066+.23*bell((p.y-.38)*5.));
        col=mix(col*.55,col,.19+.81*clear);
        // Keep pale gas from outshining violet. The stars and lettering
        // retain their white points even in the least saturated palette.
        float exposure=palette==1?.61:(palette==2?.68:.72);
        col*=exposure+.14*smoothstep(.58,1.,max(col.r,max(col.g,col.b)));
        stars*=mix(g.rim,float3(1),.56)*.86;
    } else {
        col=mix(col*float3(.54,.43,.65),col,.14+.86*clear);
    }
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
float profile(float2 p, float halfW,int style) {
    if(style==0) return roundBox(p,float2(halfW,.5),.196);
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
float diamond(float2 p,float2 extent) {
    return (dot(abs(p)/extent,float2(1.))-1.)*min(extent.x,extent.y);
}
float line(float d,float w,float aa) { return fade(w-aa*.55,w+aa*.55,abs(d)); }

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
    int contour=int(u.options.x);
    int palette=int(u.options.y);
    bool secondary=palette!=0;
    Glass glass=companion(palette);
    // The second patch of sky drifts more slowly. A press on either
    // action still sends out a wave with the same velocity.
    if(secondary) time=time*.62+2.83;
    float energy=u.options.w>.5 ? .5:1.;
    float d=profile(p,halfW,contour);
    float2 mouse=p-u.cursor.xy;
    float3 aura=style==2?float3(.29,.26,1.):(style==1?float3(.78,.24,.81):float3(.66,.22,1.));
    float3 metal=style==0?float3(.84,.75,1.):(style==1?float3(1.,.727,.397):float3(.56,.78,1.));
    if(secondary) {
        aura=glass.halo*.76;
        metal=glass.rim*(.77+.16*hover);
    }
    float pulse=.53+.47*sin(.95*time+style*2.08);
    float highlight=hover*bell(length(mouse)*1.9);
    Lens lens={float2(0.),float3(0.),0.,0.};
    for (int i=0;i<4;i++) disturb(lens,p-u.event[i].xy,u.event[i].z,style);
    if(secondary) lens.light=dot(lens.light,float3(.23,.48,.29))*mix(metal,float3(1.),.16);
    float light=saturate(hover*.58+lens.flash+.26*pulse);
    float glow=(.116+.239*light)*bell(max(d,0.)*4.2)+.30*bell(max(d,0.)*19.);
    float alpha=fade(.1,.51,d);
    float3 outer=aura*glow;
    float shadow=fade(-.2,.30,d-.14*p.y-.04)*.79;
    float4 result=float4(outer*.87*energy,shadow)*alpha;
    // The secondary halo falls off inside the gap between controls.
    if(secondary) result*=fade(.078,.178,d)*float4(.74,.74,.74,1.);
    if (d<aa*1.5) {
        float depth=-d;
        float2 coord=p+lens.delta*mix(.36,1.,energy)+mouse*bell(length(mouse)*2.1)*(.055*hover+.61*held);
        float3 col=nebula(tex,coord,palette,time,aa,span);
        col*=secondary?float3(.87,.85,.89):float3(.87,.83,.93);
        // A shoulder on bright values keeps detail in a hot gas filament.
        float3 peak=max(col-.75,0.);
        col=min(col,.75)+peak/(1.+peak*2.1);
        col=col*(1.-lens.compression)+lens.light*(1.-.66*bell(p.x*1.24/span));
        col+=aura*(.13*highlight+.11*hover)+(secondary?metal:float3(.59,.39,1.))*.045*pulse;
        col+=flare(coord-float2(1.46*span+.14*sin(time*.69),-.16+.088*cos(time*.57)),.013,metal)*(.86+.39*pulse);
        if(style!=1) col+=flare(coord-float2(-1.28*span+.1*cos(.6*time),.135+.14*sin(.46*time)),.015,metal)*(1.26-.55*pulse);
        float3 highlights=max(col-.84,0.);
        col=min(col,.84)+highlights/(1.+highlights*3.7);
        float center=bell(p.x*1.72/span)*bell((p.y-.015)*3.02);
        float3 cap=secondary?glass.base+.49*glass.dust+.23*glass.core:float3(.31,.105,.54);
        col=mix(col,min(col,cap),center*.89);
        col*=1.-.17*center;
        // The polished edge remains still, including when a wave passes it.
        col=mix(secondary?glass.base+.46*glass.dust:float3(.242,.113,.44),col,energy);
        if (u.options.z<.5) {
            float width=max(.016,aa);
            col*=1.-.2*bell(depth*11.);
            col=mix(col,metal*(.92-.255*p.y+.09*hover),fade(width-.54*aa,width+.54*aa,depth));
        } else {
            float side=1.-smoothstep(.0,.155,depth);
            col*=1.-.41*side;
            col+=aura*.195*bell((depth-.06)*21.);
            col+=metal*.18*bell((depth-.039)*38.);
            float incident=sin(p.x*4.4+p.y*2.3-.38*time);
            float spec=powr(saturate(.5+.5*incident),8.);
            float gleam=bell((p.x-1.66*span*sin(.43*time+float(style)*2.)+.42*p.y)*6.6);
            float rim=.62-.32*p.y+.23*incident+.36*spec+gleam+light*.18;
            float3 brass=mix(metal,float3(1.),.26*spec);
            col=mix(col,secondary?.57*glass.base:float3(.102,.037,.185),fade(.023-aa,.023+aa,depth));
            col=mix(col,brass*rim,line(depth-.009,.008,aa));
            col+=brass*(.67+.51*spec)*line(depth-.035,.0035,aa);
            col+=brass*bell(depth*29.)*(.25*spec+.61*gleam);
            col+=brass*.64*line(depth-.015,.003,aa)*max(-p.y,0.)*2.;
            float xEdge=halfW-abs(p.x);
            float2 tip=float2(xEdge-.151,p.y);
            float inset=depth-.068;
            float arc=fade(.28,.77,xEdge);
            float detail=line(inset,.0034,aa)*arc;
            if(contour==2) {
                detail+=line(abs(p.y)*.7+.213-xEdge,.004,aa)*fade(.195,.32,abs(p.y));
            }
            float small=diamond(tip,float2(.034,.09));
            col=mix(col,brass*(1.15+.27*spec),saturate(detail*.92+fade(-aa,aa,small)));
            col+=brass*.22*bell(length(tip)*19.);
        }
        col+=.009*(hash(floor(v.position.xy))-.5);
        float2 tc=p/float2(3.36,.82)+.5;
        float4 ink=0.;
        if(all(tc>0.) && all(tc<1.)) ink=sampleUI(label,tc,400.*aa);
        col=col*(1.-ink.a)+ink.rgb;
        result=mix(result,float4(col,1.),fade(-aa*.56,aa*.56,d));
    }
    return result;
}


float3 gallery(Noise tex,float2 p) {
    float2 g=(p-.5)*float2(1.6,1.);
    float a=fbm(tex,g*2.6+3.57,6);
    float f=fbm(tex,g*float2(4.3,6.1)+1.9*a,6);
    float band=bell((g.y-.42*g.x+.43*(a-.5))*2.1);
    float edge=1.-bell(g.x*1.78);
    float3 sky=mix(float3(.018,.015,.048),float3(.055,.041,.111),band);
    sky+=float3(.080,.032,.116)*sq(f)*band;
    sky+=float3(.074,.031,.149)*sq(f)*edge;
    sky+=float3(.046,.032,.127)*bell(length(g-float2(.15,.05))*2.4);
    sky*=1.-.44*length(g);
    float3 stars=lightField(g+4.8,58.,.033,1.,0.,.00061)*.42;
    stars+=lightField(g+2.,16.,.015,0.,.46,.00064)*.84;
    return sky+stars*(.16+.39*edge);
}
float3 table(Noise tex,float2 uv) {
    float2 p=(uv-.5)*float2(1.60,1.);
    float2 g=p-float2(0.,.001);
    float f=fbm(tex,p*5.137,7);
    float a=fbm(tex,p*14.3+f*1.92,6);
    float n=fbm(tex,p*55.3+a*2.9,4);
    float detail=.23*f+.57*a+.2*n;
    float3 stone=mix(float3(.037,.033,.092),float3(.138,.237,.251),sq(saturate(detail+.17)));
    stone+=float3(.042,.093,.092)*sq(n);
    float marble=abs(f+.31*a+.09*n-.74);
    stone+=float3(.074,.136,.115)*bell(marble*57.)*detail;
    stone=mix(stone,stone.bgr*float3(.72,.76,1.34),smoothstep(.1,.74,abs(p.x)));
    float r=length(g);
    float ring=0.;
    for(int i=0;i<3;i++) {
        float d=length(g+float2(.565*float(i-1),0.));
        ring+=bell((d-.269)*1110.)+bell((d-.279)*1560.)*.83;
        ring+=.41*bell((d-.405)*890.);
    }
    stone+=float3(.27,.184,.08)*ring*(.38+.58*f);
    stone+=float3(.078,.133,.124)*bell(r*2.25);
    stone*=1.-.3*bell((abs(g.y)-.29)*11.);
    stone*=.41+.59*smoothstep(.036,.31,uv.y)*fade(.705,1.05,uv.y);
    stone*=1.-.38*powr(abs(p.x)*1.26,2.);
    return stone;
}

fragment float4 scene(Vary v [[stage_in]],constant int &mode [[buffer(0)]],Noise tex [[texture(0)]]) {
    float3 bg=(mode==0||mode==4)?gallery(tex,v.uv):table(tex,v.uv);
    return float4(bg+.011*(hash(v.position.xy)-.5),1.);
}
fragment float4 sprite(Vary v [[stage_in]],texture2d<float> tex [[texture(0)]]) {
    return sampleUI(tex,v.uv,abs(dfdx(v.uv.x))*float(tex.get_width()));
}
