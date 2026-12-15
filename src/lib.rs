wit_bindgen::generate!({ path: "wit", world: "command-plugin" });
use craft::plugin::{commands, control, types::{FieldFailure, PluginError}};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};
use std::f64::consts::PI;
struct Plugin;
fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}
fn num(v: &Value, k: &str, default: f64, low: f64, high: f64) -> Result<f64, PluginError> {
    let x = if v.get(k).is_some() { v[k].as_f64().ok_or_else(||invalid(k,"Expected a number"))? } else { default };
    if !x.is_finite() || x < low || x > high { return Err(invalid(k, format!("Expected {low}..{high}"))); } Ok(x)
}
fn int(v: &Value, k: &str, default: f64, low: f64, high: f64) -> Result<u32, PluginError> {
    let x=num(v,k,default,low,high)?; if x.fract()!=0.0 {return Err(invalid(k,"Expected integer"));} Ok(x as u32)
}
fn string<'a>(v:&'a Value,k:&str,default:&'a str)->Result<&'a str,PluginError>{
    if let Some(x)=v.get(k){x.as_str().ok_or_else(||invalid(k,"Expected text"))}else{Ok(default)}
}
fn radius(p:f64,n:u32)->f64 {p/(2.0*(PI/n as f64).sin())}
fn choose(p:f64,target:f64,rule:&str)->(u32,bool){
    let mut best:Option<(u32,f64)>=None; let mut fallback=(6,f64::INFINITY);
    for n in 6..=80 {let dp=2.0*radius(p,n);let e=(dp-target).abs(); if e<fallback.1 {fallback=(n,e);}
      if (rule=="below" && dp>target+1e-10)||(rule=="above" && dp<target-1e-10){continue;}
      if best.map_or(true,|b|e<b.1){best=Some((n,e));}}
    best.map(|b|(b.0,true)).unwrap_or((fallback.0,false))
}
struct Spec {d:f64,a:f64,p:f64,c:f64,t:f64,g:f64,w:f64,shaft:f64,fit:f64,n:u32,r:f64,h:f64,depth:f64,groove:f64,hub_d:f64,hub_h:f64,name:String, report:Value, bad:Vec<String>}
fn calculate(v:&Value)->Result<Spec,PluginError>{
    let preset=string(v,"preset","4.5-6")?;
    let (d,a,p,c)=match preset {
       "3.2-4"=>(3.2,3.2,4.0,1.0),"3.8-9"=>(3.8,3.8,9.0,1.2),"4.5-6"=>(4.5,4.5,6.0,1.8),"4.5-6.2"=>(4.5,4.5,6.2,1.8),"4.5-12"=>(4.5,4.5,12.0,1.8),"oval-6.2-4.5-12"=>(4.5,6.2,12.0,1.8),"oval-6.5-5.8-13.5"=>(5.8,6.5,13.5,2.0),
       "custom"|"custom-oval"=>{let d=num(v,"d",4.5,0.5,15.0)?;let a=if preset=="custom-oval"{num(v,"a",4.5,0.5,20.0)?}else{d};(d,a,num(v,"p",6.0,0.6,40.0)?,num(v,"cord",1.8,0.1,8.0)?)}, _=>return Err(invalid("preset","Unknown preset"))};
    let t=num(v,"clear",0.15,0.0,2.0)?;let g=num(v,"guide",0.5,0.0,5.0)?;let w=num(v,"width",8.0,1.0,40.0)?;let shaft=num(v,"shaft",5.0,1.0,25.0)?;let fit=num(v,"shaft_fit",0.0,0.0,2.0)?;
    let hub_d=num(v,"hub_d",12.0,1.0,100.0)?;let hub_h=num(v,"hub_h",0.0,0.0,40.0)?;
    let mode=string(v,"mode","n")?;let rule=string(v,"rule","nearest")?;if !["nearest","below","above"].contains(&rule){return Err(invalid("rule","Unknown rule"));}
    let target=num(v,"target",31.0,1.0,1000.0)?;
    let (n,possible)=match mode{"n"=>(int(v,"n",16.0,6.0,80.0)?,true),"d"=>choose(p,target,rule),_=>return Err(invalid("mode","Unknown mode"))};
    let steps=int(v,"steps",200.0,1.0,2000.0)?;let micro=int(v,"micro",16.0,1.0,256.0)?;if !micro.is_power_of_two(){return Err(invalid("micro","Expected power of two"));}
    let travel=num(v,"travel",1000.0,0.0,50000.0)?;
    let r=radius(p,n);let h=r*(1.0-(PI/n as f64).cos());let depth=h+c/2.0+t;let groove=c+2.0*t;
    let advance=n as f64*p;let bridge=p-a-2.0*t;let wall=r-(d/2.0+t)-(shaft+fit)/2.0;let mut bad=Vec::new();let mut warn=Vec::new();
    if p<=a {bad.push("Pitch must exceed tangential bead length".into());} if bridge<=0.0 {bad.push("Pockets overlap".into());}else if bridge<0.8 {warn.push("Thin estimated bridge");}
    if wall<=0.0 {bad.push("Pocket intersects shaft bore".into());}else if wall<2.0 {warn.push("Thin estimated shaft wall");}
    if c>=d.min(a){bad.push("Cord must be smaller than bead".into());}
    if w<d+2.0*t {warn.push("Wheel thickness less than pocket diameter");} if n<10 {warn.push("Check polygon effect");} if !possible {warn.push("Target rule cannot be satisfied in range 6–80");}
    if (a-d).abs()>1e-9 {warn.push("Oval calculation is approximate; oval CAD not implemented");}
    let name=string(v,"body_name","BallChainWheel")?.to_string();if name.trim().is_empty(){return Err(invalid("body_name","Name must not be empty"));}
    let report=json!({"preset":preset,"units":"mm","pockets":n,"ball_radial_diameter":d,"ball_tangential_length":a,"pitch":p,"cord_diameter":c,"radial_clearance":t,"wheel_width":w,"shaft_diameter":shaft,"shaft_diametral_allowance":fit,"pitch_radius":r,"pitch_diameter":2.0*r,"target_delta":2.0*r-target,"target_possible":possible,"angle_degrees":360.0/n as f64,"chain_advance_per_revolution":advance,"pocket_radial_diameter":d+2.0*t,"pocket_tangential_diameter":a+2.0*t,"guide_envelope_diameter":2.0*r+d.max(a)+2.0*t+2.0*g,"ball_envelope_diameter":2.0*r+d.max(a),"pocket_bridge_estimate":bridge,"chord_sagitta":h,"cord_groove_min_width":groove,"cord_groove_min_depth_below_pitch_radius":depth,"estimated_wall_to_shaft":wall,"travel_per_full_step":advance/steps as f64,"travel_per_microstep":advance/(steps*micro) as f64,"motor_microsteps_for_travel":(travel/advance*(steps*micro) as f64).round(),"motor_revolutions_for_travel":travel/advance,"warnings":warn,"errors":bad,"cad_validated":false});
    Ok(Spec{d,a,p,c,t,g,w,shaft,fit,n,r,h,depth,groove,hub_d,hub_h,name,report,bad})
}
fn call(id:&str,args:Value)->Result<(),PluginError>{
    let raw=commands::run(id,&args.to_string())?;let result:Value=serde_json::from_str(&raw).map_err(|e|invalid("host_reply",e))?;
    if result.get("error").is_some_and(|x|!x.is_null() && x!=false){return Err(invalid(id,result["error"].to_string()));} Ok(())
}
fn generate(s:&Spec)->Result<(),PluginError>{
    if !s.bad.is_empty(){return Err(invalid("geometry",s.bad.join("; ")));}
    if (s.a-s.d).abs()>1e-9{return Err(invalid("preset","3D generation for spherical beads only in v0.1"));}
    if s.w <= s.d+2.0*s.t {return Err(invalid("width","Use thickness greater than pocket diameter for this prototype"));}
    if s.r-s.depth <= (s.shaft+s.fit)/2.0 || s.groove>=s.w {return Err(invalid("cord","Groove intersects shaft or spans wheel width"));}
    if s.hub_h>0.0 && (s.hub_d<=s.shaft+s.fit || s.hub_d/2.0>=s.r-s.d/2.0-s.t){return Err(invalid("hub_d","Hub must fit inside pocket ring and surround bore"));}
    let name=&s.name; let z=s.w/2.0;
    call("solid.cylinder",json!({"radius":s.r,"height":s.w,"base":[0,0,0],"operation":"new","body_name":name}))?;
    if s.hub_h>0.0{call("solid.cylinder",json!({"diameter":s.hub_d,"height":s.hub_h+0.1,"base":[0.0,0.0,s.w-0.1],"operation":"join","targets":[name],"name":"Hub"}))?;}
    call("solid.cylinder",json!({"diameter":s.shaft+s.fit,"height":s.w+s.hub_h+2.0,"base":[0,0,-1],"operation":"cut","targets":[name],"name":"Shaft bore"}))?;
    for i in 0..s.n{
        if control::cancelled(){return Err(PluginError::Cancelled);}
        let angle=2.0*PI*i as f64/s.n as f64;
        call("solid.sphere",json!({"diameter":s.d+2.0*s.t,"center":[s.r*angle.cos(),s.r*angle.sin(),z],"operation":"cut","targets":[name],"name":format!("Bead pocket {:02}",i+1)}))?;
        control::progress((i+1) as f32/(s.n+2) as f32,"Cutting bead seats");
    }
    // Annular channel with a rectangular section, radially open. Depth follows HTML sagitta rule.
    let sketch=format!("{}-Cord-groove",name);
    call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,0,1]}}))?;
    call("sketch.rectangle.two_point",json!({"p0":[s.r-s.depth,z-s.groove/2.0],"p1":[s.r+1.0,z+s.groove/2.0]}))?;
    call("sketch.finish",json!({}))?;
    call("solid.revolve",json!({"sketch":sketch,"axis":"Z","angle":360,"operation":"cut","targets":[name],"name":"Open cord groove"}))?;
    control::progress(1.0,"Wheel generated"); Ok(())
}
impl Guest for Plugin {
    fn execute(entry:String,params:String)->Result<String,PluginError>{
        let p:Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
        let mut s=calculate(&p)?;
        match entry.as_str(){"calculate"=>{},"generate"=>{generate(&s)?;s.report["body"]=json!(s.name);},_=>return Err(invalid("entry","Unknown entry"))}
        Ok(s.report.to_string())
    }
}
export!(Plugin);
