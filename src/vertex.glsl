#version 300 es
layout(location=0) in vec4 position_uv;
layout(location=1) in vec4 bounds;
layout(location=2) in vec4 style;
layout(location=3) in vec4 top_color;
layout(location=4) in vec4 bottom_color;
layout(location=5) in vec4 stroke;
layout(location=6) in vec4 radii;
flat out vec4 corners;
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
 // Project the frame corners once per vertex. The rasterizer interpolates
 // the gradient coordinate across both triangles, including rounded edges.
 if(style.z < -0.5){
   vec2 axis=vec2(cos(style.w),sin(style.w));
   float span=max(dot(abs(axis),extent),0.0001);
   uv.x=0.5+dot(local-0.5*extent,axis)/span;
 }
 corners=radii; params=style;
 a=top_color; b=bottom_color; edge=stroke;
}
