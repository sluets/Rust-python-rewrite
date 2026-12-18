#version 300 es
precision highp float;
uniform sampler2D atlas;
in vec2 uv;
in vec2 local;
flat in vec2 extent;
flat in vec4 params;
flat in vec4 corners;
flat in vec4 a;
flat in vec4 b;
flat in vec4 edge;
out vec4 pixel;
vec4 premul(vec4 c){return vec4(c.rgb*c.a,c.a);}
void main(){
 if(params.z>0.5 && params.z<2.5){
   vec4 sample_color=texture(atlas,uv);
   pixel=params.z>1.5 ? premul(sample_color) : premul(a)*sample_color.a;
   return;
 }
 vec2 half_size=extent*.5;
 vec2 pair = local.y < half_size.y ? corners.xy : corners.wz;
 float r=min(local.x < half_size.x ? pair.x : pair.y,min(half_size.x,half_size.y));
 vec2 q=abs(local-half_size)-half_size+r;
 float d=length(max(q,0.))+min(max(q.x,q.y),0.)-r;
 float outer=clamp(.5-d,0.,1.);
 if(params.z>2.5){
   // Raster and vector uploads are both premultiplied before mip generation.
   vec4 sample_color=texture(atlas,uv);
   if(params.z>3.5){
     // A symbolic one-tone source maps directly to the chosen theme color.
     // Preserve internal contrast in multitone icons using the source's
     // normalized luminance, without replacing its original alpha mask.
     float range=edge.y-edge.x;
     float luminance=dot(sample_color.rgb,vec3(.2126,.7152,.0722))/max(sample_color.a,.0001);
     float shade=range>.08 ? .35+.65*clamp((luminance-edge.x)/range,0.,1.) : 1.;
     float alpha=sample_color.a*a.a;
     pixel=vec4(mix(b.rgb,a.rgb,shade)*alpha,alpha)*outer;
   }else{
     pixel=sample_color*outer;
   }
   return;
 }
 float inner=clamp(.5-d-params.y,0.,1.);
 if(params.z < -0.5){
   vec4 stroke=mix(premul(edge),premul(b),clamp(uv.x,0.,1.));
   pixel=premul(a)*inner+stroke*(outer-inner);
   return;
 }
 pixel=mix(premul(a),premul(b),local.y/extent.y)*inner+premul(edge)*(outer-inner);
}
