struct Params {view:vec4f,w:vec4f,g:vec4f,k:vec4f,tint:vec4f,audio:vec4f,orbit:vec4f,rotation:vec4f,lights:vec4f,gold:vec4f,nodes:array<vec4f,263>}
@group(0) @binding(0) var<uniform> hud:Params;
@group(1) @binding(0) var bg_tex:texture_2d<f32>;
@group(1) @binding(1) var bg_samp:sampler;
var<private> u:vec4f;
struct Out {
 @builtin(position) pos:vec4f,
 @location(0) uv:vec2f,
 @location(1) color:vec4f,
 @location(2) @interpolate(flat) kind:u32,
}
fn hash(i:f32)->f32 {let s=u32(i)*747796405u+2891336453u;let v=((s >> ((s >> 28u)+4u)) ^ s)*277803737u;return f32((v >> 22u)^v)/4294967296.;}
fn rotate(v:vec2f,a:f32)->vec2f{
 let c=cos(a);let s=sin(a);return vec2f(c*v.x-s*v.y,s*v.x+c*v.y);
}
fn center()->vec2f {
 if u.w==2.{return u.xy*.5;}
 let offset=select(vec2f(-16.,18.),vec2f(-30.,7.),u.x>=1024.);
 return select(u.xy*.5+offset,u.xy*.5,u.w<0.);
}
fn size()->f32{
 if u.w==2.{return min(u.x,u.y)*.84;}
 return max(1.,select(min((u.x-34.)*.9,(u.y-2.)*.49),min(u.x,u.y)*1.24,u.w<0.));
}
@vertex fn vertex(@builtin(vertex_index) vid:u32,@builtin(instance_index) id:u32)->Out{
 u=hud.view;let layer=hud.orbit.w;let quad=array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(-1,1),vec2f(-1,1),vec2f(1,-1),vec2f(1,1));
 let v=quad[vid];var o:Out;o.uv=v;o.kind=0u;o.color=vec4f(1.);
 var xy=(v+1.)*.5*u.xy;
 if id==262u || id==263u {
  let spark=hud.nodes[id-1u];xy=spark.xy+v*6.;o.kind=2u;o.color=vec4f(1.,.93,.78,spark.z);
 }
 if (id>0u && id<=261u) || id>=6000u {
  let total=clamp(round(u.x*u.y/9000.),70.,260.);
  let back=round(total*.46);
  let mid=back+round(total*.34);
  let count=mid+round(total*.20);
  let link=id>=6000u;
  let n=u32(count-back);
  let i=select(f32(id-1u),back+f32((id-6000u)/n),link);
  let j=back+f32((id-6000u)%n);
  if i>=count || (link && j<=i) {
   o.pos=vec4f(2.,2.,0.,1.); return o;
  }
  let a=hud.nodes[u32(i)].xy;
  let behindPanel=hud.rotation.w!=0. && u.x>=1024. && (a.x<u.x*.25 || a.x>u.x*.75);
  let visibility=select(1.,.15,behindPanel)*select(1.,smoothstep(.25,.42,length(a-center())/size()),hud.rotation.w!=0.);
  let nearLayer=i>=mid;
  let k=hash(i+21.);
  let pulse=.87+.13*sin(u.z*1.2+i);
  let opacity=visibility*pulse*select(.35+.25*k,.55+.33*k,nearLayer);
  let radius=select(2.+1.2*k,3.6+2.*k,nearLayer);
  let tint=select(vec3f(.55,.92,.81),vec3f(.69,.97,.6),nearLayer);
  o.color=vec4f(tint,opacity);
  if i<back {
   o.kind=2u;
   xy=a+v*(.6+k)*1.4;
   o.color=vec4f(.67,.86,.88,visibility*(.15+.2*k));
  }else if !link {
   // Approximate the frosted panel by spreading the light of occluded particles.
   o.kind=select(1u,2u,behindPanel);
   if behindPanel {xy=a+v*radius*5.;} else {
   xy=a+rotate(v*radius*1.8,i+sin(i)*u.z*.31);}
  }else{
   let near=hud.nodes[u32(j)].xy;
   let reach=105.+select(0.,30.,nearLayer)+select(0.,30.,j>=mid);
   let limit=distance(near,a);
   if limit>=reach{o.pos=vec4f(2.,2.,0.,1.);return o;}
   let dir=(near-a)/max(limit,1.);
   xy=mix(a,near,v.x*.5+.5)+vec2f(-dir.y,dir.x)*v.y*.56;
   o.kind=3u;o.color.a=visibility*(.32+select(0.,.115,nearLayer)+select(0.,.115,j>=mid))*(1.-limit/reach);
  }
 }
 if id>522u && id<6000u {
  let i=f32(id-523u);let t=u.z;var p:vec3f;
  let w=hud.w;let g=hud.g;let k=hud.k;let audio=hud.audio;
  let tint=select(hud.tint.rgb,vec3f(dot(hud.tint.rgb,vec3f(.2126,.7152,.0722))),u.w==0.);
  var width=.75;
  let scan=sin(t*2.1)*.94;
  if layer==1. || (layer==2. && i>=2600.) || (layer==3. && i<2600.) || layer==4. {
    o.pos=vec4f(2.,2.,0.,1.);return o;
  }
  if i<2600. {
   let y=1.-2.*i/2599.;let h=sqrt(max(0.,1.-y*y));let a=2.39996323*i;
   let jitter=vec3f(hash(i),hash(i+1.),hash(i+2.))-.5;
   let n=normalize(vec3f(cos(a)*h,y,sin(a)*h)+jitter*.025);
   let phi=acos(n.y);let theta=atan2(n.z,n.x);let phase=hash(i+7.)*6.283185;
   var xz=rotate(n.xz,w.z*(n.y*2.1*sin(t*2.)+sin(t*1.6+phase*.4)*.55));
   p=vec3f(xz.x,n.y,xz.y);
   let lon=select(theta,round(theta*1.90986)/1.90986,id%2u==0u);
   let lat=select(round(phi*2.54648)/2.54648,phi,id%2u==0u);
   p=mix(p,vec3f(sin(lat)*cos(lon),cos(lat),sin(lat)*sin(lon)),g.x);
   let shell=(id-523u)%3u;
   xz=rotate(n.xz,t*array<f32,3>(1.35,-.85,.42)[shell]);
   let yz=rotate(vec2f(n.y,xz.y),select(0.,.48,shell==1u));
   p=mix(p,vec3f(xz.x,yz)*array<f32,3>(.52,.88,1.2)[shell],g.y);
   p=mix(p,n*.77/max(max(abs(n.x),abs(n.y)),abs(n.z)),g.z);
   let pol=phi*2.-t*2.6;let tor=.78+.34*cos(pol);
   p=mix(p,vec3f(tor*cos(theta),.38*sin(pol),tor*sin(theta)),k.x);
   let band=exp(-(n.y-scan)*(n.y-scan)/.0075);
   let beam=exp((cos(theta-t*2.4+3.141593)-1.)/.045);
   let stream=fract((1.-n.y)*1.8+t*1.55+hash(round(n.x*5.)+12.*round(n.z*5.)+100.))-.12;
   let head=exp(-stream*stream*81.);
   var disp=w.x*(sin(t*1.6)*.035+sin(n.x*2.5+t*1.1)*cos(n.y*2.5-t*.9)*.03);
   disp+=w.y*(-.07+sin(abs(n.y)*10.-t*6.5)*.085+audio.x*.24+audio.y*.18*sin(n.y*14.-t*10.));
   disp+=w.z*(sin(p.x*4.+t*4.5)*cos(p.y*4.-t*3.8)*sin(p.z*4.+t*3.2)*.22+sin(t*6.+phase)*.04);
   disp+=w.w*(audio.x*.25+sin(n.x*5.+t*11.)*cos(n.y*5.-t*9.)*(.07+audio.y*.26)+hash(i)*audio.z*.44);
   disp+=dot(g,vec4f(beam*.14,sin(phase*3.+t*4.2)*.035,head*.07,band*.22-.03));
   disp+=k.y*(sin(n.x*7.+t*4.)*sin(n.y*7.-t*4.)*sin(n.z*7.)*.16+sin(t*8.)*.05);
   disp+=k.z*k.w*(.18+hash(i)*.26+sin(n.x*9.)*cos(n.y*9.)*.12);
   let roll=rotate(p.xy,hud.rotation.z);
   xz=rotate(vec2f(roll.x,p.z),-hud.rotation.y);
   p=vec3f(xz.x,rotate(vec2f(roll.y,xz.y),hud.rotation.x))*1.72*(1.+disp);
   width=max(1.,size()*.0205/(5.1-p.z));
   // Compensate for the minimum point footprint on smaller canvases.
   let density=mix(.79,1.08,smoothstep(310.,510.,size()));
   let crest=saturate(.14+abs(disp)*2.+g.w*band+g.z*head+g.x*beam+k.z*k.w*.55);
   o.kind=4u;o.color=vec4f(mix(tint,vec3f(1.),crest)*(.85+.15*sin(t*2.6+phase)),density*(.34+.23*hash(i)+.07*p.z+g.w*band+g.x*beam+g.z*head));
  }else{
   let second=i>=3320.;let a=(i-2600.)*6.2831853/720.;
   let radius=select(2.06,2.19,second);
   // Electron's idle ring speeds and initial XYZ Euler rotations.
   let spin=audio.w;
   let pitch=select(1.00530965+spin,-.78539816,second);
   let yaw=select(.2+.6*spin,.5-.85*spin,second);
   let angle=a+select(0.,.4712389+.55*spin,second);
   let xz=rotate(vec2f(cos(angle),0.),-yaw);
   let yz=rotate(vec2f(sin(angle),xz.y),pitch);
   p=vec3f(xz.x,-yz.x,yz.y)*radius;
   var alpha=hud.tint.a*.5;
   if i>=4040. {
    let slice=select(0.,scan,g.w>g.x);
    p=vec3f(cos(a),0.,sin(a))*1.8*sqrt(1.-slice*slice)+vec3f(0.,slice*1.72,0.);
    alpha*=g.w+g.x;
   }
   o.color=vec4f(tint,alpha);o.kind=2u;width=1.1;
  }
  let rot=rotate(p.xz,hud.orbit.y);
  p=vec3f(rot.x,rotate(vec2f(p.y,rot.y),hud.orbit.x));
  xy=center()+p.xy*size()/(2.*tan(radians(29.))*(5.1-p.z))+v*width;
 }
 o.pos=vec4f((xy/u.xy*2.-1.)*vec2f(1.,-1.),0.,1.);
 return o;
}
// Analytic equivalents of the radial canvas stops in procedural-textures.ts.
fn glow(d:f32)->f32{
 let a=mix(1.,.86,saturate(d/.22));
 let b=mix(a,.22,saturate((d-.22)/.33));
 return mix(b,0.,saturate((d-.55)/.45));
}
fn backplate_base(uv:vec2f,r:f32)->vec3f{
 let d0=length((uv-vec2f(.22,.12))*u.xy)/(.95*max(u.x,u.y));
 var rgb=mix(vec3f(47,106,60),vec3f(31,86,72),saturate(d0/.22));
 rgb=mix(rgb,vec3f(18,60,74),saturate((d0-.22)/.23));
 rgb=mix(rgb,vec3f(10,35,51),saturate((d0-.45)/.23));
 rgb=mix(rgb,vec3f(4,10,22),saturate((d0-.68)/.32));
 let green=hud.lights.xy;
 let blue=hud.lights.zw;
 let gold=hud.gold.xy;
 rgb+=vec3f(80,210,120)*.10*saturate(1.-length((uv-green)*u.xy)/(.55*u.y));
 rgb+=vec3f(35,175,200)*.09*saturate(1.-length((uv-blue)*u.xy)/(.45*u.y));
 rgb+=vec3f(255,195,110)*.045*saturate(1.-length((uv-gold)*u.xy)/(.22*u.y));
 let edge=length((uv-.5)*u.xy)/u.y;
 rgb=mix(rgb,vec3f(6,4,16),.55*saturate((edge-.35)/.70))/255.;
 // Preserve dashboard lighting. Utility pages use a subtler glass wash.
 rgb=mix(rgb,vec3f(1.),select(vec3f(.004,.008,.005),vec3f(.02),hud.rotation.w!=0. || u.w<0.));
 if u.w==2.{rgb=vec3f(2.,6.,17.)/255.;}
 if hud.rotation.w==0. || hud.orbit.w==1.{return rgb;}
 if hud.orbit.w>1.{rgb=vec3f(0.);}
 rgb*=1.-.65*(1.-smoothstep(.22,.40,r));
 if hud.orbit.w==0. || hud.orbit.w==4. {
  let t=u.z;let w=hud.w;let g=hud.g;let k=hud.k;let bass=hud.audio.x;
  let scale=2.45+w.x*sin(t*1.6)*.15+w.y*(.25+bass*.7)+w.z*(.35+sin(t*6.)*.28)+w.w*(.45+bass*1.15)+g.x*.25+g.y*(.35+sin(t*3.5)*.2)-k.x*.55+k.z*k.w*.95;
  let opacity=.36+w.w*(.2+bass*.28)+w.z*.14+k.z*k.w*.35-k.x*.12;
  let glowTint=select(hud.tint.rgb,vec3f(dot(hud.tint.rgb,vec3f(.2126,.7152,.0722))),u.w==0.);
  rgb+=glowTint*opacity*glow(r*11.31/scale);
 }
 return rgb;
}
fn pulse_ring(r:f32)->vec3f{
 let pulse=hud.orbit.z;
 if pulse>=1.{return vec3f(0.);}
 let dist=r-.29*(1.+.35*pulse);
 let glowTint=select(hud.tint.rgb,vec3f(dot(hud.tint.rgb,vec3f(.2126,.7152,.0722))),u.w==0.);
 return glowTint*.65*(1.-pulse)*(1.-pulse)*exp(-dist*dist*80000.);
}
@fragment fn bg_pixel(o:Out)->@location(0) vec4f {
 u=hud.view;
 let uv=o.uv*.5+.5;
 let r=length((uv*u.xy-center())/size());
 return vec4f(max(backplate_base(uv,r),vec3f(0.)),1.);
}
@fragment fn bg_blit(o:Out)->@location(0) vec4f {
 u=hud.view;
 let uv=o.uv*.5+.5;
 var rgb=textureSampleLevel(bg_tex,bg_samp,uv,0.).rgb;
 if hud.rotation.w!=0. && hud.orbit.w!=1. {
  if hud.orbit.w==0. || hud.orbit.w==4. {
   if hud.orbit.z<1. {
    let r=length((uv*u.xy-center())/size());
    rgb+=pulse_ring(r);
   }
  }
  let noise=fract(52.982*fract(dot(o.pos.xy,vec2f(.06711,.005837))))-.5;
  rgb+=noise*.026;
 }
 return vec4f(max(rgb,vec3f(0.)),1.);
}
@fragment fn pixel(o:Out)->@location(0) vec4f {
 u=hud.view;let d=length(o.uv);
 if o.kind==0u {
  let uv=o.uv*.5+.5;let r=length((uv*u.xy-center())/size());
  var rgb=backplate_base(uv,r);
  if hud.rotation.w==0. || hud.orbit.w==1.{return vec4f(rgb,1.);}
  if hud.orbit.w==0. || hud.orbit.w==4. {
   rgb+=pulse_ring(r);
  }
  let noise=fract(52.982*fract(dot(o.pos.xy,vec2f(.06711,.005837))))-.5;
  rgb+=noise*.026;
  if u.w<0. {return vec4f(rgb,1.-smoothstep(.34,.397,r));}
  return vec4f(max(rgb,vec3f(0.)),1.);
 }
 var alpha=o.color.a;
 if o.kind==4u {alpha*=glow(d);}
 if o.kind==1u {alpha*=.2*exp(-d*d*3.)+select(0.,.65,abs(o.uv.x)<(.4-o.uv.y)*.53 && o.uv.y>-.36);}
 if o.kind==2u {alpha*=exp(-d*d*4.);}
 return vec4f(o.color.rgb,alpha);
}


