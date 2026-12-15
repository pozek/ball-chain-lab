#![recursion_limit = "512"]
wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });
use craft::plugin::{commands, control, types::{FieldFailure, PluginError}};
use exports::craft::plugin::entry::Guest;
use exports::craft::plugin::dialog_provider::Guest as DialogGuest;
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
// The wheel blank has radius Rp; the envelope includes the beads, clearance and guide reserve.
fn diameter(p:f64,n:u32,d:f64,a:f64,t:f64,g:f64,basis:&str)->f64 {
    2.0*radius(p,n)+if basis=="envelope" {d.max(a)+2.0*t+2.0*g} else {0.0}
}
fn fits(rule:&str,size:f64,target:f64)->bool {
    match rule {"below"=>size<=target+1e-9,"above"=>size>=target-1e-9,_=>true}
}
fn geometry_errors(n:u32,p:f64,d:f64,a:f64,c:f64,t:f64,w:f64,bore:f64,hub_d:f64,hub_h:f64)->Vec<String>{
    let r=radius(p,n);let h=r*(1.0-(PI/n as f64).cos());let mut bad=Vec::new();
    if p<=a || p-a-2.0*t<=0.0 {bad.push("Adjacent bead pockets overlap. Use a longer pitch or less clearance; increasing the wheel diameter alone will not solve this.".into());}
    if r-d/2.0-t<=bore/2.0 {bad.push("The pockets intersect the bore. Increase the wheel diameter or use a smaller shaft.".into());}
    if c>=d.min(a){bad.push("The cord is not thinner than the bead. Check your chain measurements.".into());}
    if w<=d+2.0*t {bad.push("Wheel thickness must exceed the pocket diameter. Increase wheel thickness.".into());}
    if r-h-c/2.0-t<=bore/2.0 || c+2.0*t>=w {bad.push("The cord groove would intersect the bore or split the wheel. Increase wheel size or thickness.".into());}
    if hub_h>0.0 && (hub_d<=bore || hub_d/2.0>=r-d/2.0-t){bad.push("The hub must surround the bore and fit inside the pocket ring. Change hub diameter or wheel size.".into());}
    bad
}
struct Spec {d:f64,t:f64,w:f64,shaft:f64,fit:f64,n:u32,r:f64,depth:f64,groove:f64,hub_d:f64,hub_h:f64,name:String, report:Value, bad:Vec<String>}
fn calculate(v:&Value)->Result<Spec,PluginError>{
    let preset=string(v,"preset","4.5-6")?;
    let (d,a,p,c)=match preset {
       "3.2-4"=>(3.2,3.2,4.0,1.0),"3.8-9"=>(3.8,3.8,9.0,1.2),"4.5-6"=>(4.5,4.5,6.0,1.8),"4.5-6.2"=>(4.5,4.5,6.2,1.8),"4.5-12"=>(4.5,4.5,12.0,1.8),"oval-6.2-4.5-12"=>(4.5,6.2,12.0,1.8),"oval-6.5-5.8-13.5"=>(5.8,6.5,13.5,2.0),
       "custom"|"custom-oval"=>{let d=num(v,"d",4.5,0.5,15.0)?;let a=if preset=="custom-oval"{num(v,"a",4.5,0.5,20.0)?}else{d};(d,a,num(v,"p",6.0,0.6,40.0)?,num(v,"cord",1.8,0.1,8.0)?)}, _=>return Err(invalid("preset","Unknown preset"))};
    let t=num(v,"clear",0.15,0.0,2.0)?;let g=num(v,"guide",0.5,0.0,5.0)?;let w=num(v,"width",8.0,1.0,40.0)?;let shaft=num(v,"shaft",5.0,1.0,25.0)?;let fit=num(v,"shaft_fit",0.0,0.0,2.0)?;
    let hub_d=num(v,"hub_d",12.0,1.0,100.0)?;let hub_h=num(v,"hub_h",0.0,0.0,40.0)?;
    let mode=string(v,"mode","d")?;let rule=string(v,"rule","below")?;
    if !["nearest","below","above"].contains(&rule){return Err(invalid("rule","Unknown sizing rule"));}
    let basis=string(v,"diameter_basis","envelope")?;
    if !["envelope","wheel","pitch"].contains(&basis){return Err(invalid("diameter_basis","Unknown diameter reference"));}
    let target=num(v,"target_pitch_diameter",35.0,1.0,1000.0)?;
    let bore=shaft+fit;
    let mut candidates:Vec<(u32,f64,bool)>= (6..=80).map(|n| {
        let size=diameter(p,n,d,a,t,g,basis);
        let good=geometry_errors(n,p,d,a,c,t,w,bore,hub_d,hub_h).is_empty();
        (n,size,good)
    }).collect();
    candidates.sort_by(|x,y|(x.1-target).abs().total_cmp(&(y.1-target).abs()).then(x.0.cmp(&y.0)));
    let recommended=candidates.iter().find(|x|x.2&&fits(rule,x.1,target)).copied();
    let fallback=candidates.iter().find(|x|x.2).copied().unwrap_or(candidates[0]);
    let (n,possible)=match mode {"n"=>(int(v,"n",16.0,6.0,80.0)?,true),"d"=>(recommended.unwrap_or(fallback).0,recommended.is_some()),_=>return Err(invalid("mode","Unknown sizing mode"))};
    let steps=int(v,"steps",200.0,1.0,2000.0)?;let micro=int(v,"micro",16.0,1.0,256.0)?;if !micro.is_power_of_two(){return Err(invalid("micro","Expected power of two"));}
    let travel=num(v,"travel",1000.0,0.0,50000.0)?;
    let r=radius(p,n);let h=r*(1.0-(PI/n as f64).cos());let depth=h+c/2.0+t;let groove=c+2.0*t;
    let advance=n as f64*p;let bridge=p-a-2.0*t;let wall=r-(d/2.0+t)-bore/2.0;
    let mut bad=geometry_errors(n,p,d,a,c,t,w,bore,hub_d,hub_h);let mut warn=Vec::new();
    let size=diameter(p,n,d,a,t,g,basis);
    let min_size=candidates.iter().filter(|x|x.2).map(|x|x.1).reduce(f64::min);
    let max_size=candidates.iter().filter(|x|x.2).map(|x|x.1).reduce(f64::max);
    if mode=="d" && !possible {
        if let (Some(lo),Some(hi))=(min_size,max_size){bad.push(format!("No feasible wheel meets your diameter rule. The feasible range is {:.2} to {:.2} mm (6–80 pockets). Change the diameter limit, chain or shaft.",lo,hi));}
        else if bad.is_empty(){bad.push("No feasible wheel found. Review the chain, shaft and thickness.".into());}
    }
    if bridge>0.0 && bridge<0.8 {warn.push("Thin estimated bridge: test the printed part for strength.");}
    if wall>0.0 && wall<2.0 {warn.push("Limited material around the shaft: consider a larger wheel.");}
    if n<10 {warn.push("Low pocket count: chain movement may be uneven. Consider a larger wheel.");}
    if rule=="nearest" && mode=="d" && size>target+1e-9 {warn.push("Nearest option exceeds the target. Use Maximum diameter for a strict space limit.");}
    let oval=preset.starts_with("oval-")||preset=="custom-oval"||(a-d).abs()>1e-9;
    if oval {warn.push("Oval beads: sizing is approximate; 3D generation is not supported yet.");}
    let alternatives:Vec<Value>=candidates.iter().filter(|x|x.2).take(5).map(|x|json!({"pockets":x.0,"diameter":x.1,"pitch_diameter":2.0*radius(p,x.0),"delta":x.1-target,"meets_rule":fits(rule,x.1,target)})).collect();
    let name=string(v,"body_name","BallChainWheel")?.to_string();if name.trim().is_empty(){return Err(invalid("body_name","Name must not be empty"));}
    let report=json!({"preset":preset,"units":"mm","pockets":n,"ball_radial_diameter":d,"ball_tangential_length":a,"pitch":p,"cord_diameter":c,"radial_clearance":t,"wheel_width":w,"shaft_diameter":shaft,"shaft_diametral_allowance":fit,"pitch_radius":r,"pitch_diameter":2.0*r,"target_delta":size-target,"diameter_basis":basis,"requested_diameter":target,"selected_diameter":size,"wheel_outside_diameter":2.0*r,"minimum_feasible_diameter":min_size,"maximum_feasible_diameter":max_size,"alternatives":alternatives,"oval":oval,"can_generate":bad.is_empty()&&!oval,"verdict":if !bad.is_empty(){"Not feasible"}else if oval{"Sizing only"}else if !warn.is_empty(){"Feasible with cautions"}else{"Geometrically feasible"},"target_possible":possible,"angle_degrees":360.0/n as f64,"chain_advance_per_revolution":advance,"pocket_radial_diameter":d+2.0*t,"pocket_tangential_diameter":a+2.0*t,"guide_envelope_diameter":2.0*r+d.max(a)+2.0*t+2.0*g,"ball_envelope_diameter":2.0*r+d.max(a),"pocket_bridge_estimate":bridge,"chord_sagitta":h,"cord_groove_min_width":groove,"cord_groove_min_depth_below_pitch_radius":depth,"estimated_wall_to_shaft":wall,"travel_per_full_step":advance/steps as f64,"travel_per_microstep":advance/(steps*micro) as f64,"motor_microsteps_for_travel":(travel/advance*(steps*micro) as f64).round(),"motor_revolutions_for_travel":travel/advance,"warnings":warn,"errors":bad,"cad_validated":false});
    Ok(Spec{d,t,w,shaft,fit,n,r,depth,groove,hub_d,hub_h,name,report,bad})
}
fn reply(id:&str,args:Value)->Result<Value,PluginError>{
    let raw=commands::run(id,&args.to_string())?;let result:Value=serde_json::from_str(&raw).map_err(|e|invalid("host_reply",e))?;
    if result.get("error").is_some_and(|x|!x.is_null() && x!=false){return Err(invalid(id,result["error"].to_string()));} Ok(result)
}
fn call(id:&str,args:Value)->Result<(),PluginError>{reply(id,args).map(|_|())}
// Inspect the whole feature history, including sketches and deleted/suppressed bodies.
// A name is a namespace for this wheel and all its authored features.
fn contains_namespace(v:&Value, candidate:&str)->bool {
    match v {
        Value::String(x) => x.eq_ignore_ascii_case(candidate) || x.to_ascii_lowercase().starts_with(&format!("{}-",candidate.to_ascii_lowercase())),
        Value::Array(xs) => xs.iter().any(|x|contains_namespace(x,candidate)),
        Value::Object(xs) => xs.iter().any(|(k,x)|k.eq_ignore_ascii_case(candidate) || k.to_ascii_lowercase().starts_with(&format!("{}-",candidate.to_ascii_lowercase())) || contains_namespace(x,candidate)),
        _ => false,
    }
}
fn available_name(history:&Value, base:&str)->Option<String>{
    let base=base.trim();
    for i in 1..=10000 {
        let name=if i==1 {base.to_owned()} else {format!("{}-{:02}",base,i)};
        if !contains_namespace(history,&name) {return Some(name);}
    }
    None
}
fn generate(s:&Spec)->Result<String,PluginError>{
    if !s.bad.is_empty(){return Err(invalid("geometry",s.bad.join("; ")));}
    if s.report["oval"]==true{return Err(invalid("preset","Oval bead sizing is available, but 3D generation currently supports spherical beads only."));}
    if s.w <= s.d+2.0*s.t {return Err(invalid("width","Use thickness greater than pocket diameter for this prototype"));}
    if s.r-s.depth <= (s.shaft+s.fit)/2.0 || s.groove>=s.w {return Err(invalid("cord","Groove intersects shaft or spans wheel width"));}
    if s.hub_h>0.0 && (s.hub_d<=s.shaft+s.fit || s.hub_d/2.0>=s.r-s.d/2.0-s.t){return Err(invalid("hub_d","Hub must fit inside pocket ring and surround bore"));}
    let history=reply("document.inspect",json!({"timeline":"summary","bodies":"names"}))?;
    if !history.is_object(){return Err(invalid("body_name","Could not inspect existing CAD feature names."));}
    let allocated=available_name(&history,&s.name).ok_or_else(||invalid("body_name","No unused wheel name found. Choose another name."))?;
    let name=&allocated; let z=s.w/2.0;
    let blank=format!("{}-Blank",name);
    let mut features=vec![blank.clone()];
    call("solid.cylinder",json!({"radius":s.r,"height":s.w,"base":[0,0,0],"operation":"new","body_name":name,"name":blank}))?;
    if s.hub_h>0.0 {
        let hub=format!("{}-Hub",name);
        call("solid.cylinder",json!({"diameter":s.hub_d,"height":s.hub_h+0.1,"base":[0.0,0.0,s.w-0.1],"operation":"join","targets":[name],"name":hub}))?;
        features.push(hub);
    }
    call("solid.cylinder",json!({"diameter":s.shaft+s.fit,"height":s.w+s.hub_h+2.0,"base":[0,0,-1],"operation":"cut","targets":[name],"name":format!("{}-Shaft bore",name)}))?;
    features.push(format!("{}-Shaft bore",name));
    for i in 0..s.n{
        if control::cancelled(){return Err(PluginError::Cancelled);}
        let angle=2.0*PI*i as f64/s.n as f64;
        call("solid.sphere",json!({"diameter":s.d+2.0*s.t,"center":[s.r*angle.cos(),s.r*angle.sin(),z],"operation":"cut","targets":[name],"name":format!("{}-Bead pocket {:02}",name,i+1)}))?;
        features.push(format!("{}-Bead pocket {:02}",name,i+1));
        control::progress((i+1) as f32/(s.n+2) as f32,"Cutting bead seats");
    }
    // Annular channel with a rectangular section, radially open. Depth follows HTML sagitta rule.
    let sketch=format!("{}-Cord-groove",name);
    call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,0,1]}}))?;
    call("sketch.rectangle.two_point",json!({"p0":[s.r-s.depth,z-s.groove/2.0],"p1":[s.r+1.0,z+s.groove/2.0]}))?;
    call("sketch.finish",json!({}))?;
    call("solid.revolve",json!({"sketch":sketch,"axis":"Z","angle":360,"operation":"cut","targets":[name],"name":format!("{}-Open cord groove",name)}))?;
    features.push(sketch);
    features.push(format!("{}-Open cord groove",name));
    // Group only the explicit feature names created by this invocation.
    call("timeline.group",json!({"name":format!("{} | {} pockets",name,s.n),"features":features}))?;
    control::progress(1.0,"Wheel generated"); Ok(allocated)
}
impl Guest for Plugin {
    fn execute(entry:String,params:String)->Result<String,PluginError>{
        let p:Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
        if entry=="help" {
            let topic=p.get("topic").and_then(Value::as_str).unwrap_or("start");
            return Ok(json!({"topic":topic,"explanation":help_text(topic),"guide":"For full-size, zoomable drawings open User-Guide.html from the distribution folder in your browser."}).to_string());
        }
        let mut s=calculate(&p)?;
        match entry.as_str(){"calculate"=>{},"generate"=>{let actual=generate(&s)?;s.report["body"]=json!(actual);},_=>return Err(invalid("entry","Unknown entry"))}
        Ok(s.report.to_string())
    }
}
fn summarize(s:&Spec,show_target:bool)->String {
    let r=&s.report;
    let mut msg=format!("{} | {} pockets | wheel Ø {:.2} mm | chain + guide Ø {:.2} mm | travel {:.1} mm/rev.",r["verdict"].as_str().unwrap_or("Review"),s.n,2.0*s.r,r["guide_envelope_diameter"].as_f64().unwrap_or(0.0),r["chain_advance_per_revolution"].as_f64().unwrap_or(0.0));
    if show_target && r["target_possible"]==true {if let Some(delta)=r["target_delta"].as_f64(){msg.push_str(&format!(" Target difference: {:+.2} mm.",delta));}}
    for key in ["errors","warnings"] {if let Some(items)=r[key].as_array(){for item in items {if let Some(t)=item.as_str(){if msg.len()+t.len()<880 {msg.push(' ');msg.push_str(t);}}}}}
    msg
}
fn help_text(topic:&str)->&'static str { match topic {
 "chain-3.2-4"=>"Spherical beads: 3.2 mm diameter, 4 mm pitch, nominal cord 1 mm. Verify with a caliper. The small pitch allows compact wheels, but the bridges are narrow.",
 "chain-3.8-9"=>"Spherical beads: 3.8 mm diameter, 9 mm pitch, nominal cord 1.2 mm. Verify actual dimensions.",
 "chain-4.5-6"=>"Spherical beads: 4.5 mm diameter, 6 mm pitch, nominal cord 1.8 mm. This is the default preset.",
 "chain-4.5-6.2"=>"Spherical beads: 4.5 mm diameter, 6.2 mm pitch, nominal cord 1.8 mm. The small difference from 6 mm pitch matters over a full revolution.",
 "chain-4.5-12"=>"Spherical beads: 4.5 mm diameter, 12 mm pitch, nominal cord 1.8 mm. Longer pitch means a larger wheel for the same pocket count.",
 "chain-oval-6.2-4.5-12"=>"Oval bead: 6.2 mm along the chain, 4.5 mm across, 12 mm pitch. Nominal cord 1.8 mm. Approximate sizing only; no CAD generation.",
 "chain-oval-6.5-5.8-13.5"=>"Oval bead: 6.5 mm along the chain, 5.8 mm across, 13.5 mm pitch. Nominal cord 2 mm. Approximate sizing only; no CAD generation.",
 "measure"=>"Measure the bead width across the chain, bead length along the chain, and cord diameter. Measure across 11 beads (10 pitch intervals) and divide the centre-to-centre distance by 10. For equal spherical beads, outside-to-outside distance minus one bead diameter gives the centre distance.",
 "diameters"=>"Wheel outside diameter is the blank diameter (also the pitch diameter in this design). The chain and guide envelope includes the beads, radial clearance and guide reserve. Use Maximum envelope when space is restricted. The guide itself is not generated.",
 "clearance"=>"Radial bead clearance is added on both sides: pocket diameter = bead diameter + 2 × clearance. Bore allowance is diametral and is added once to the shaft diameter. Test printed tolerances on your printer.",
 "groove"=>"The open cord channel is calculated from chain pitch, cord diameter and clearance. The cord follows chords, not the circular arc. Wheel thickness must exceed pocket diameter; the groove must not reach the bore.",
 "hub"=>"Shaft diameter plus bore allowance defines the bore. Set hub extension to zero to omit it. The hub must surround the bore and stay inside the pocket ring. No D-flat or set screw is modelled yet.",
 "motor"=>"Chain advance per revolution = pocket count × pitch. Divide by full steps per revolution and microsteps per step for nominal travel per pulse. Actual positioning depends on motor, load and missed steps.",
 "limits"=>"Only spherical bead pockets are generated. Oval presets are for approximate sizing. The plugin checks geometry, not torque, strength or safety. Test engagement and retention with a real chain. Keep blind cords away from children.",
 _=>"Select your chain, choose a maximum diameter and enter the shaft size. Read the live recommendation and nearby options, then enable Preview to inspect the solid. Generate Wheel commits the model. Select a topic for a short explanation. Open User-Guide.html in your browser for full-size zoomable drawings."
}}
impl DialogGuest for Plugin {
    fn update_fields(entry:String,values:String)->Result<String,PluginError>{
        let v:Value=serde_json::from_str(&values).map_err(|e|invalid("params",e))?;
        if entry=="help" {return Ok(json!({"topic":{"hint":format!("{} Full-size diagrams: open User-Guide.html from the release folder in your browser.",help_text(v["topic"].as_str().unwrap_or("start")))}}).to_string());}
        if entry!="generate" {return Ok("{}".into());}
        let key=if v["mode"].as_str()==Some("n"){"n"}else{"target_pitch_diameter"};
        let mut patches=serde_json::Map::new();
        match calculate(&v) {
            Ok(s)=>{
                let mut hint=summarize(&s,key!="n");
                if key!="n" {if let Some(rows)=s.report["alternatives"].as_array(){let opts:Vec<String>=rows.iter().map(|x|format!("{} pockets / {:.2} mm{}",x["pockets"],x["diameter"].as_f64().unwrap_or(0.0),if x["meets_rule"]==true{""}else{" (outside rule)"})).collect();if !opts.is_empty()&&hint.len()+opts.join("; ").len()<980{hint.push_str(" Nearby options: ");hint.push_str(&opts.join("; "));}}}
                patches.insert(key.into(),json!({"hint":hint}));
                if v["advanced"]==true {patches.insert("travel".into(),json!({"hint":format!("Nominal travel {:.4} mm per pulse; {:.0} pulses for this travel.",s.report["travel_per_microstep"].as_f64().unwrap_or(0.0),s.report["motor_microsteps_for_travel"].as_f64().unwrap_or(0.0))}));}
                patches.insert("preset".into(),json!({"hint":format!("Bead {:.2} × {:.2} mm; pitch {:.2} mm; cord {:.2} mm.",s.report["ball_radial_diameter"].as_f64().unwrap_or(0.0),s.report["ball_tangential_length"].as_f64().unwrap_or(0.0),s.report["pitch"].as_f64().unwrap_or(0.0),s.report["cord_diameter"].as_f64().unwrap_or(0.0))}));
            }, Err(_)=>{patches.insert(key.into(),json!({"hint":"Check the entered dimensions and motor settings. Microsteps must be a power of two (1–256)."}));}
        }
        Ok(Value::Object(patches).to_string())
    }
}
export!(Plugin);

#[cfg(test)]
mod naming_tests {
    use super::*;
    #[test] fn orphan_sketch_reserves_name(){
        let doc=json!({"bodies":[],"timeline":[{"name":"BallChainWheel-Cord-groove"}]});
        assert_eq!(available_name(&doc,"BallChainWheel").as_deref(),Some("BallChainWheel-02"));
    }
    #[test] fn repeated_wheels_reserve_all_names(){
        let doc=json!({"bodies":["BallChainWheel"],"timeline":[{"name":"BallChainWheel-02-Cord-groove"}]});
        assert_eq!(available_name(&doc,"BallChainWheel").as_deref(),Some("BallChainWheel-03"));
    }
    #[test] fn empty_design_keeps_requested_name(){
        assert_eq!(available_name(&json!({"timeline":[],"bodies":[]}),"MyWheel").as_deref(),Some("MyWheel"));
    }
}
