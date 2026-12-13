varying vec4 paint;
#ifdef HALO
varying vec2 uv;
uniform float power;
void main() {
    float r=max(0.0,1.0-length(uv));
    float q=r*r;
    PIXEL=vec4(paint.rgb,paint.a*q*(1.0+power*q));
}
#else
varying vec3 n;
varying vec3 view;
void main() {
    if(dot(n,n)<0.001) {
        PIXEL=paint;
    } else {
        vec3 N=normalize(n), V=normalize(view);
        vec3 L=vec3(-0.462,0.755,0.465);
        float diff=dot(N,L);
        float edge=1.0-max(0.0,dot(N,V));
        float fres=edge*edge*edge;
        float shine=max(0.0,dot(N,normalize(L+V)));
        float sky=0.5+0.5*N.y;
        vec3 base=paint.rgb;
        vec3 light=mix(vec3(0.51,0.45,0.67),vec3(0.77,0.83,0.98),sky);
        light+=vec3(0.43,0.37,0.31)*max(0.0,diff);
        // The four states use a wrapped diffuse lobe, polished rim
        // or luminous core. Other scenery keeps the standard toy light.
        if (paint.a<0.92) {
            vec3 c;
            float rim=edge*edge;
            if(paint.a<0.38){
                c=base*(0.86+0.075*diff+0.11*sky)+vec3(0.08,0.055,0.08);
                c+=vec3(.18,.13,.06)*rim;
            }else if(paint.a<0.63){
                c=base*(.8+.23*diff+.06*sky);
                c+=vec3(.48,.89,1.)*(.043+.78*rim);
                c+=vec3(.93,.99,1.)*smoothstep(.953,.997,shine)*.68;
                c+=vec3(.16,.39,.46)*smoothstep(.5,.92,-N.y);
            }else{
                c=base*(.91+.31*diff);
                c+=vec3(.72,.52,1.)*(.11+.83*rim);
                c+=vec3(1.,.84,.97)*smoothstep(.916,.999,shine)*.57;
            }
            PIXEL=vec4(c,1.);
            return;
        }
        vec3 c=base*light;
        float s2=shine*shine, s4=s2*s2, s8=s4*s4, s16=s8*s8;
        c+=vec3(0.79,0.89,1.0)*(0.42*s16*s16*s16*s4+0.07*s8);
        c+=vec3(0.37,0.76,0.99)*fres*(0.085+0.36*sky);
        c+=vec3(0.95,0.37,0.18)*max(0.0,dot(N,vec3(0.78,0.38,-0.48)))*fres*0.45;
        PIXEL=vec4(c,1.0);
    }
}
#endif
