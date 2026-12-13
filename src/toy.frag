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
        vec3 c=base*light;
        float s2=shine*shine, s4=s2*s2, s8=s4*s4, s16=s8*s8;
        c+=vec3(0.79,0.89,1.0)*(0.42*s16*s16*s16*s4+0.07*s8);
        c+=vec3(0.37,0.76,0.99)*fres*(0.085+0.36*sky);
        c+=vec3(0.95,0.37,0.18)*max(0.0,dot(N,vec3(0.78,0.38,-0.48)))*fres*0.45;
        PIXEL=vec4(c,1.0);
    }
}
#endif
