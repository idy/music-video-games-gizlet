attribute vec3 vertexPosition;
attribute vec3 vertexNormal;
attribute vec4 vertexColor;
uniform mat4 mvp;
uniform vec3 eye;
varying vec4 paint;
varying vec3 n;
varying vec3 view;
void main() {
    gl_Position=mvp*vec4(vertexPosition,1.0);
    n=vertexNormal;
    paint=vertexColor;
    view=normalize(eye-vertexPosition);
}
