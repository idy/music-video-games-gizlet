// Tile-friendly turbulence evaluated only on the menu planet surfaces.
varying vec4 paint;
varying vec3 n;
varying vec3 view;
uniform float age;
float stellar_noise(vec3 p) {
    vec3 i=floor(p),f=fract(p);
    f=f*f*(3.0-2.0*f);
    float offset=dot(i, vec3(1.,17.,113.));
    vec4 x=offset+vec4(0.,1.,17.,18.);
    vec4 a=fract((x*0.1031));
    vec4 b=fract((x+113.)*0.1031);
    a*=a+33.33;b*=b+33.33;
    vec4 g=mix(fract(a*(a+a)),fract(b*(b+b)),f.z);
    return mix(mix(g.x,g.y,f.x),mix(g.z,g.w,f.x),f.y);
}
float cloud(vec3 p){
    return .57*stellar_noise(p)+.29*stellar_noise(p.yzx*2.08+6.1)+.14*stellar_noise(p.zxy*4.4-1.1);
}
void main(){
    if(n.z < -1.5){
        float r=max(0.0,1.0-length(n.xy));
        PIXEL=vec4(paint.rgb,paint.a*r*r*(1.0+0.45*r*r));
    }else if(paint.a<0.93){
        vec3 N=normalize(n);
        vec3 V=normalize(view);
        float key=floor(paint.a*255.0+0.5);
        float kind=mod(key,5.);
        float turn=key*1.7+age*.106;
        float tilt=sin(key*2.)*.46;
        vec3 p=N;
        p.xy=mat2(cos(tilt),sin(tilt),-sin(tilt),cos(tilt))*p.xy;
        p.xz=mat2(cos(turn),sin(turn),-sin(turn),cos(turn))*p.xz;
        float h=cloud(p*3.1+mod(key,12.));
        float d=cloud(p*8.1+vec3(h*1.5,age*.014,1.5));
        float bands=(.5+.5*sin((p.y+.094*h+.025*d)*31.+key));
        vec3 base=paint.rgb;
        vec3 dawn=mix(vec3(.08,.04,.29),base,.16);
        vec3 cream=vec3(1.,.953,.81);
        vec3 ice=vec3(.68,.966,1.);
        vec3 c;
        if(kind<.5){
            float f=h+.24*(d-.42);
            c=mix(vec3(.035,.12,.56),base,.18+.78*d);
            c=mix(c,vec3(.51,.91,.61),smoothstep(.46,.49,f));
            c=mix(c,vec3(.14,.56,.49),smoothstep(.49,.53,f));
            c=mix(c,ice,smoothstep(.65,.76,d)+.4*smoothstep(.75,.92,abs(p.y)));
        }else if(kind<1.5){
            c=mix(base*.72,base*1.1,.65*h+.35*bands);
            c=mix(c,cream,.78*smoothstep(.55,.77,.52*d+.47*bands));
            c=mix(c,vec3(.94,.24,.46),.54*smoothstep(.55,.8,h));
        }else if(kind<2.5){
            c=mix(base*.4,ice,smoothstep(.22,.81,h+.22*d));
            c=mix(c,vec3(.09,.47,.77),smoothstep(.52,.77,d));
            c=mix(c,ice,smoothstep(.43,.52,abs(p.y)+.19*d));
        }else if(kind<3.5){
            c=mix(dawn,base,smoothstep(.29,.74,h));
            c=mix(c,cream,smoothstep(.47,.69,d*.34+bands*.34+h*.32)*.82);
            c+=vec3(.06,.12,.14)*smoothstep(.45,.67,bands);
        }else{
            c=mix(dawn,base,.7*h+.20*d+.08*bands);
            float crack=abs(h+.12*d-.565);
            c=mix(c,vec3(1.,.43,.1),1.-smoothstep(.011,.069,crack));
            c=mix(c,cream,1.-smoothstep(.003,.014,crack));
        }
        float lambert=dot(N,vec3(-.55,.62,.56));
        float fres=1.-max(0.,dot(N,V));
        c*=.39+.80*smoothstep(-.22,1.,lambert);
        c+=dawn*.24;
        c+=vec3(.02,.09,.24)*(1.-smoothstep(-.8,-.1,lambert));
        c+=mix(base,ice,.48)*pow(fres,2.45)*1.27;
        c+=vec3(.86,.78,.65)*pow(max(0.,dot(N,normalize(V+vec3(-.45,.72,.55)))),18.)*.29;
        PIXEL=vec4(c,1.);
    }else if(dot(n,n)<0.001){ PIXEL=paint; }
    else{
        float nl=dot(normalize(n),vec3(-.51,.61,.61));
        PIXEL=vec4(paint.rgb*(.78+.38*nl),1.);
    }
}
