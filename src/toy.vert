attribute vec3 vertexPosition;
attribute vec3 vertexNormal;
attribute vec4 vertexColor;
uniform mat4 mvp;
varying vec4 paint;
#ifdef HALO
varying vec2 uv;
#else
uniform vec3 eye;
varying vec3 n;
varying vec3 view;
#ifdef PLANET
uniform float age;
varying vec4 surface;
#endif
#endif

void main() {
    gl_Position=mvp*vec4(vertexPosition,1.0);
    paint=vertexColor;
#ifdef HALO
    uv=vertexNormal.xy;
#else
    n=vertexNormal;
#ifdef PLANET
    surface=vec4(0.);
    view=vec3(0.);
    if (paint.a<0.93) {
        // The seed and rotation are constant across each planet. Rotation
        // is linear, so interpolate the rotated normal before normalizing.
        float key=floor(paint.a*255.0+0.5);
        float tilt=sin(key*2.)*.46;
        float turn=key*1.7+age*.106;
        surface=vec4(n,age*.014);
        surface.xy=mat2(cos(tilt),sin(tilt),-sin(tilt),cos(tilt))*surface.xy;
        surface.xz=mat2(cos(turn),sin(turn),-sin(turn),cos(turn))*surface.xz;
        view=normalize(eye-vertexPosition);
    }
#else
    view=dot(n,n)<0.001 ? vec3(0.) : normalize(eye-vertexPosition);
#endif
#endif
}
