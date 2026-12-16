#version 300 es
layout(location=0) in vec4 position_uv;
layout(location=1) in vec4 bounds;
layout(location=2) in vec4 style;
layout(location=3) in vec4 top_color;
layout(location=4) in vec4 bottom_color;
layout(location=5) in vec4 stroke;
uniform vec2 screen;
out vec2 uv;
out vec2 local;
flat out vec2 extent;
flat out vec4 params;
flat out vec4 a;
flat out vec4 b;
flat out vec4 edge;
void main(){
 gl_Position=vec4(position_uv.xy/screen*vec2(2.,-2.)+vec2(-1.,1.),0.,1.);
 uv=position_uv.zw;
 local=position_uv.xy-bounds.xy;
 extent=bounds.zw;
 params=style;
 a=top_color; b=bottom_color; edge=stroke;
}
