#![recursion_limit = "512"]
wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });
use craft::plugin::{commands, control, forms, user_storage, types::{FieldFailure, PluginError}};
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
    if !x.is_finite() || x < low || x > high { return Err(invalid(k, format!("Entered {x}: use a value from {low} to {high}."))); } Ok(x)
}
fn int(v: &Value, k: &str, default: f64, low: f64, high: f64) -> Result<u32, PluginError> {
    let x=num(v,k,default,low,high)?; if x.fract()!=0.0 {return Err(invalid(k,format!("Entered {x}: use a whole number.")));} Ok(x as u32)
}
fn string<'a>(v:&'a Value,k:&str,default:&'a str)->Result<&'a str,PluginError>{
    if let Some(x)=v.get(k){x.as_str().ok_or_else(||invalid(k,"Expected text"))}else{Ok(default)}
}
fn radius(p:f64,n:u32)->f64 {p/(2.0*(PI/n as f64).sin())}
// Textile wheels use a calibrated blank radius, separate from nominal arc pitch.
fn wheel_radius(p:f64,n:u32,d:f64,textile:bool)->f64 {if textile{textile_radius(n,p,d)}else{radius(p,n)}}
fn pitch_radius(p:f64,n:u32,textile:bool)->f64 {if textile{n as f64*p/(2.0*PI)}else{radius(p,n)}}
fn diameter(p:f64,n:u32,d:f64,a:f64,t:f64,g:f64,basis:&str,textile:bool)->f64 {
    match basis {"wheel"=>2.0*wheel_radius(p,n,d,textile),"pitch"=>2.0*pitch_radius(p,n,textile),
        _=>2.0*pitch_radius(p,n,textile)+d.max(a)+2.0*t+2.0*g}
}
fn fits(rule:&str,size:f64,target:f64)->bool {
    match rule {"below"=>size<=target+1e-9,"above"=>size>=target-1e-9,_=>true}
}
fn geometry_errors(n:u32,p:f64,d:f64,a:f64,c:f64,t:f64,w:f64,bore:f64,hub_d:f64,hub_h:f64,textile:bool)->Vec<String>{
    let r=wheel_radius(p,n,d,textile);let pr=if textile{r+d/900.0}else{r};let h=r*(1.0-(PI/n as f64).cos());let mut bad=Vec::new();
    if p<=a || 2.0*pr*(PI/n as f64).sin()<=a+2.0*t {bad.push("Adjacent bead pockets overlap. Use a longer pitch or less clearance; increasing the wheel diameter alone will not solve this.".into());}
    if pr-d/2.0-t<=bore/2.0 {bad.push("The pockets intersect the bore. Increase the wheel diameter or use a smaller shaft.".into());}
    if c>=d.min(a){bad.push("The cord is not thinner than the bead. Check your chain measurements.".into());}
    if w<=d+2.0*t {bad.push("Wheel thickness must exceed the pocket diameter. Increase wheel thickness.".into());}
    if r-(if textile{c}else{h+c/2.0+t})<=bore/2.0 || (if textile{c}else{c+2.0*t})>=w {bad.push("The cord groove would intersect the bore or split the wheel. Increase wheel size or thickness.".into());}
    if hub_h>0.0 && (hub_d<=bore || hub_d/2.0>=pr-d/2.0-t){bad.push("The hub must surround the bore and fit inside the pocket ring. Change hub diameter or wheel size.".into());}
    bad
}
struct Spec {textile:bool,d:f64,t:f64,w:f64,shaft:f64,fit:f64,n:u32,r:f64,hub_d:f64,hub_h:f64,name:String, profile:String, flat_span:f64, screw:bool, screw_d:f64, report:Value, bad:Vec<String>}
fn calculate(v:&Value)->Result<Spec,PluginError>{calculate_model(v,None)}
fn calculate_model(v:&Value,model:Option<bool>)->Result<Spec,PluginError>{
    let preset=string(v,"preset","4.5-6")?;
    let textile=model.unwrap_or(preset=="4.5-12"||preset=="custom-textile");
    let (d,a,p,c)=match preset {
       "3.2-4"=>(3.2,3.2,4.0,1.0),"3.8-9"=>(3.8,3.8,9.0,1.2),"4.5-6"=>(4.5,4.5,6.0,1.8),"4.5-6.2"=>(4.5,4.5,6.2,1.8),"4.5-12"=>(4.5,4.5,12.0,1.8),"oval-6.2-4.5-12"=>(4.5,6.2,12.0,1.8),"oval-6.5-5.8-13.5"=>(5.8,6.5,13.5,2.0),
       "custom"|"custom-textile"|"custom-oval"=>{let d=num(v,"d",4.5,0.5,15.0)?;let a=if preset=="custom-oval"{num(v,"a",4.5,0.5,20.0)?}else{d};(d,a,num(v,"p",6.0,0.6,40.0)?,num(v,"cord",1.8,0.1,8.0)?)}, _=>return Err(invalid("preset","Unknown preset"))};
    let t=num(v,"clear",0.15,0.0,2.0)?;let g=num(v,"guide",0.5,0.0,5.0)?;let w=num(v,"width",8.0,1.0,40.0)?;let shaft=num(v,"shaft",5.0,1.0,25.0)?;let fit=num(v,"shaft_fit",0.0,0.0,2.0)?;
    let hub_d=num(v,"hub_d",12.0,1.0,100.0)?;let hub_h=num(v,"hub_h",0.0,0.0,40.0)?;
    let profile=string(v,"shaft_profile","round")?.to_string();
    if !["round","d-flat"].contains(&profile.as_str()){return Err(invalid("shaft_profile","Unknown shaft profile"));}
    let flat_span=num(v,"flat_span",4.5,0.1,25.0)?;
    let screw=v.get("screw").and_then(Value::as_bool).unwrap_or(false);
    let screw_d=num(v,"screw_d",2.5,0.5,8.0)?;
    let mode=string(v,"mode","d")?;let rule=string(v,"rule","below")?;
    if !["nearest","below","above"].contains(&rule){return Err(invalid("rule","Unknown sizing rule"));}
    let basis=string(v,"diameter_basis","envelope")?;
    if !["envelope","wheel","pitch"].contains(&basis){return Err(invalid("diameter_basis","Unknown diameter reference"));}
    let target=num(v,"target_pitch_diameter",35.0,1.0,1000.0)?;
    let bore=shaft+fit;
    let mut candidates:Vec<(u32,f64,bool)>= (6..=80).map(|n| {
        let size=diameter(p,n,d,a,t,g,basis,textile);
        let good=geometry_errors(n,p,d,a,c,t,w,bore,hub_d,hub_h,textile).is_empty();
        (n,size,good)
    }).collect();
    candidates.sort_by(|x,y|(x.1-target).abs().total_cmp(&(y.1-target).abs()).then(x.0.cmp(&y.0)));
    let recommended=candidates.iter().find(|x|x.2&&fits(rule,x.1,target)).copied();
    let fallback=candidates.iter().find(|x|x.2).copied().unwrap_or(candidates[0]);
    let candidate=string(v,"candidate","auto")?;
    let (n,possible)=match mode {"n"=>(int(v,"n",16.0,6.0,80.0)?,true),"d"=>{
        if candidate=="auto" {(recommended.unwrap_or(fallback).0,recommended.is_some())} else {
            let chosen=candidate.parse::<u32>().map_err(|_|invalid("candidate","Choose Automatic or a listed pocket count."))?;
            if !candidates.iter().any(|x|x.0==chosen&&x.2&&fits(rule,x.1,target)){return Err(invalid("candidate","That option no longer fits. Choose Automatic or change the diameter limit."));}
            (chosen,true)
        }
    },_=>return Err(invalid("mode","Unknown sizing mode"))};
    let steps=int(v,"steps",200.0,1.0,2000.0)?;let micro=int(v,"micro",16.0,1.0,256.0)?;if !micro.is_power_of_two(){return Err(invalid("micro",format!("Entered {micro}: choose 1, 2, 4, 8, 16, 32, 64, 128 or 256 microsteps.")));}
    let travel=num(v,"travel",1000.0,0.0,50000.0)?;
    let r=wheel_radius(p,n,d,textile);let pr=if textile{r+d/900.0}else{r};let rp=pitch_radius(p,n,textile);let h=rp*(1.0-(PI/n as f64).cos());let depth=if textile{c}else{h+c/2.0+t};let groove=if textile{c}else{c+2.0*t};
    let advance=n as f64*p;let bridge=2.0*pr*(PI/n as f64).sin()-a-2.0*t;let wall=pr-(d/2.0+t)-bore/2.0;
    let mut bad=geometry_errors(n,p,d,a,c,t,w,bore,hub_d,hub_h,textile);let mut warn=Vec::new();
    if profile=="d-flat" && (flat_span<=shaft/2.0 || flat_span>=shaft){bad.push(format!("D shaft across-flat distance {:.3} mm is invalid for a {:.3} mm shaft. Use a value strictly between {:.3} and {:.3} mm.",flat_span,shaft,shaft/2.0,shaft));}
    if screw && (hub_h<screw_d+2.0 || (hub_d-bore)/2.0<1.0 || screw_d>=shaft){bad.push(format!("Radial pilot Ø {screw_d:.2} mm: hub height {:.2} mm (minimum {:.2}), radial wall {:.2} mm (minimum 1.00); pilot must be smaller than shaft Ø {:.2} mm.",hub_h,screw_d+2.0,(hub_d-bore)/2.0,shaft));}
    let size=diameter(p,n,d,a,t,g,basis,textile);
    let min_size=candidates.iter().filter(|x|x.2).map(|x|x.1).reduce(f64::min);
    let max_size=candidates.iter().filter(|x|x.2).map(|x|x.1).reduce(f64::max);
    if mode=="d" && !possible {
        if let (Some(lo),Some(hi))=(min_size,max_size){bad.push(format!("No feasible wheel meets your diameter rule. The feasible range is {:.2} to {:.2} mm (6–80 pockets). Change the diameter limit, chain or shaft.",lo,hi));}
        else if bad.is_empty(){bad.push("No feasible wheel found. Review the chain, shaft and thickness.".into());}
    }
    if bridge>0.0 && bridge<0.8 {warn.push("Thin estimated bridge: test the printed part for strength.");}
    if wall>0.0 && wall<2.0 {warn.push("Limited material around the shaft: consider a larger wheel.");}
    if textile && !((d-4.5).abs()<1e-8&&(p-12.05).abs()<1e-8&&(c-1.8).abs()<1e-8&&(t-0.05).abs()<1e-8&&[8,10].contains(&n)) {warn.push("Textile geometry is calibrated from a measured reference chain; verify fit with your actual chain.");}
    if n<10 {warn.push("Low pocket count: chain movement may be uneven. Consider a larger wheel.");}
    if rule=="nearest" && mode=="d" && size>target+1e-9 {warn.push("Nearest option exceeds the target. Use Maximum diameter for a strict space limit.");}
    let oval=preset.starts_with("oval-")||preset=="custom-oval"||(a-d).abs()>1e-9;
    if oval {warn.push("Oval beads: sizing is approximate; 3D generation is not supported yet.");}
    let allowed:Vec<Value>=candidates.iter().filter(|x|x.2&&fits(rule,x.1,target)).take(8).map(|x|json!({"pockets":x.0,"diameter":x.1})).collect();
    let alternatives:Vec<Value>=candidates.iter().filter(|x|x.2).take(5).map(|x|json!({"pockets":x.0,"diameter":x.1,"pitch_diameter":2.0*pitch_radius(p,x.0,textile),"delta":x.1-target,"meets_rule":fits(rule,x.1,target)})).collect();
    let name=string(v,"body_name","BallChainWheel")?.to_string();if name.trim().is_empty(){return Err(invalid("body_name","Name must not be empty"));}
    let report=json!({"shaft_profile":profile,"flat_span":flat_span,"set_screw_pilot":screw,"screw_d":screw_d,"hub_extension":hub_h,"hub_diameter":hub_d,"preset":preset,"units":"mm","pockets":n,"ball_radial_diameter":d,"ball_tangential_length":a,"pitch":p,"cord_diameter":c,"radial_clearance":t,"wheel_width":w,"shaft_diameter":shaft,"shaft_diametral_allowance":fit,"geometry_model":if textile{"textile"}else{"chord"},"pitch_radius":rp,"pitch_diameter":2.0*rp,"pocket_center_diameter":2.0*pr,"target_delta":size-target,"diameter_basis":basis,"requested_diameter":target,"selected_diameter":size,"wheel_outside_diameter":2.0*r,"minimum_feasible_diameter":min_size,"maximum_feasible_diameter":max_size,"alternatives":alternatives,"allowed_options":allowed,"oval":oval,"can_generate":bad.is_empty()&&!oval,"verdict":if !bad.is_empty(){"Not feasible"}else if oval{"Sizing only"}else if !warn.is_empty(){"Feasible with cautions"}else{"Geometrically feasible"},"target_possible":possible,"angle_degrees":360.0/n as f64,"chain_advance_per_revolution":advance,"pocket_radial_diameter":d+2.0*t,"pocket_tangential_diameter":a+2.0*t,"guide_envelope_diameter":2.0*rp+d.max(a)+2.0*t+2.0*g,"ball_envelope_diameter":2.0*rp+d.max(a),"pocket_bridge_estimate":bridge,"chord_sagitta":h,"cord_groove_min_width":groove,"cord_groove_min_depth_below_pitch_radius":depth,"estimated_wall_to_shaft":wall,"travel_per_full_step":advance/steps as f64,"travel_per_microstep":advance/(steps*micro) as f64,"motor_microsteps_for_travel":(travel/advance*(steps*micro) as f64).round(),"motor_revolutions_for_travel":travel/advance,"warnings":warn,"errors":bad,"cad_validated":false});
    Ok(Spec{textile,d,t,w,shaft,fit,n,r,hub_d,hub_h,name,profile,flat_span,screw,screw_d,report,bad})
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
fn check_spec(s:&Spec)->Result<(),PluginError>{
    if !s.bad.is_empty(){return Err(invalid("geometry",s.bad.join("; ")));}
    if s.report["oval"]==true{return Err(invalid("preset","Oval bead sizing is available, but 3D generation currently supports spherical beads only."));}
    Ok(())
}
fn inspect()->Result<Value,PluginError>{reply("document.inspect",json!({"timeline":"summary","bodies":"names"}))}
fn rows(doc:&Value)->Result<&Vec<Value>,PluginError>{doc["timeline"].as_array().ok_or_else(||invalid("timeline","Cannot read the feature history. No geometry was changed."))}
fn feature_ids(doc:&Value)->Result<Vec<Value>,PluginError>{rows(doc)?.iter().map(|r|r.get("id").cloned().filter(|x|x.is_number()||x.is_string()).ok_or_else(||invalid("timeline","Cannot read feature identity."))).collect()}
fn body_exists(doc:&Value,name:&str)->bool{doc["bodies"].as_array().is_some_and(|xs|xs.iter().any(|x|x.as_str()==Some(name)||x["name"].as_str()==Some(name)))}
fn has_error(row:&Value)->bool{row.get("error").is_some_and(|e|!e.is_null()&&e!=false&&e.as_str()!=Some(""))}
fn verify_features(before:&Value,after:&Value,owned:&[Value])->Result<(),PluginError>{
    verify_feature_states(before,after,owned,&[])
}
fn verify_feature_states(before:&Value,after:&Value,owned:&[Value],disabled:&[Value])->Result<(),PluginError>{
    let rr=rows(after)?;
    for id in owned {
        let f=rr.iter().find(|f|f["id"]==*id).ok_or_else(||invalid("timeline","A wheel feature is missing."))?;
        let expected_disabled=disabled.contains(id);
        if f["rolled_back"]==true || (f["suppressed"]==true)!=expected_disabled || (!expected_disabled && has_error(f)) {
            return Err(invalid("geometry",format!("Feature is not in its expected state: {}",f["name"])));
        }
    }
    for f in rr.iter().filter(|f|has_error(f)&&f["suppressed"]!=true){if !rows(before)?.iter().any(|old|old["id"]==f["id"]&&old["error"]==f["error"]){return Err(invalid("geometry",format!("A feature failed to rebuild: {}",f["name"])));}}
    Ok(())
}
// Names are scoped to the stored wheel's feature IDs. A suppressed hub is retained
// in history and is never confused with a hub belonging to another wheel.
fn hub_features(doc:&Value,owned:&[Value],name:&str)->Result<Vec<Value>,PluginError>{
    let legacy=format!("{name}-Hub");
    let profile=format!("{name}-Hub-profile");
    let extension=format!("{name}-Hub extension");
    let fill_profile=format!("{name}-Hub-D-fill-profile");let fill=format!("{name}-Hub D-flat material");
    let mut has_fill_profile=false;let mut has_fill=false;
    let mut ids=Vec::new();
    let mut has_legacy=false; let mut has_profile=false; let mut has_extension=false;
    for f in rows(doc)? {
        if !owned.contains(&f["id"]) {continue;}
        match f["name"].as_str(){
            Some(n) if n==legacy.as_str()=>{if has_legacy{return Err(invalid("hub_h","Duplicate hub feature."));}has_legacy=true;ids.push(f["id"].clone());},
            Some(n) if n==profile.as_str()=>{if has_profile{return Err(invalid("hub_h","Duplicate hub profile."));}has_profile=true;ids.push(f["id"].clone());},
            Some(n) if n==extension.as_str()=>{if has_extension{return Err(invalid("hub_h","Duplicate hub extension."));}has_extension=true;ids.push(f["id"].clone());},
            Some(n) if n==fill_profile.as_str()=>{if has_fill_profile{return Err(invalid("hub_h","Duplicate hub D-fill sketch."));}has_fill_profile=true;ids.push(f["id"].clone());},
            Some(n) if n==fill.as_str()=>{if has_fill{return Err(invalid("hub_h","Duplicate hub D-fill feature."));}has_fill=true;ids.push(f["id"].clone());},
            _=>{}
        }
    }
    if (has_profile!=has_extension)||(has_fill_profile!=has_fill)||(has_fill&&!has_extension)||(has_legacy&&(has_profile||has_extension||has_fill)){return Err(invalid("hub_h","The recorded hub feature set is incomplete or ambiguous."));}
    Ok(ids)
}
fn pilot_features(doc:&Value,owned:&[Value],name:&str)->Result<Vec<Value>,PluginError>{
    let feature=format!("{name}-Set screw pilot");
    let ids:Vec<Value>=rows(doc)?.iter().filter(|f|owned.contains(&f["id"])&&f["name"].as_str()==Some(feature.as_str())).map(|f|f["id"].clone()).collect();
    if ids.len()>1{return Err(invalid("screw","Duplicate radial pilot feature."));}
    Ok(ids)
}
fn disabled_options(hub_on:bool,hub_ids:&[Value],pilot_on:bool,pilot_ids:&[Value])->Vec<Value>{
    let mut ids=Vec::new();
    if !hub_on {ids.extend(hub_ids.iter().cloned());}
    if !pilot_on {ids.extend(pilot_ids.iter().cloned());}
    ids
}
// The original bore feature stays intact; the alternative is a reversible
// correction on that same body. Identify both by owned native feature IDs.
fn bore_features(doc:&Value,owned:&[Value],name:&str)->Result<(&'static str,Vec<Value>),PluginError>{
    let round=format!("{name}-Shaft bore");let dflat=format!("{name}-D bore");
    let ds=format!("{name}-D-bore-profile");let fill_sketch=format!("{name}-D-fill-profile");
    let fill=format!("{name}-D-flat material");let cut=format!("{name}-Round bore override");
    let mut r=0;let mut d=0;let mut sk=0;let mut f=0;let mut fs=0;let mut c=0;let mut ids=Vec::new();
    for row in rows(doc)? {if !owned.contains(&row["id"]){continue;}
        let n=row["name"].as_str().unwrap_or("");
        if n==round{r+=1;}else if n==dflat{d+=1;}else if n==ds{sk+=1;}
        else if n==fill{f+=1;ids.push(row["id"].clone());}else if n==fill_sketch{fs+=1;ids.push(row["id"].clone());}
        else if n==cut{c+=1;ids.push(row["id"].clone());}
    }
    match (r,d,sk,f,fs,c) {
        (1,0,0,0,0,0)|(1,0,0,1,1,0)=>Ok(("round",ids)),
        (0,1,1,0,0,0)|(0,1,1,0,0,1)=>Ok(("d-flat",ids)),
        _=>Err(invalid("shaft_profile","The original or alternative bore feature set is incomplete or ambiguous."))
    }
}
fn disabled_with_bore(hub_on:bool,hub_ids:&[Value],pilot_on:bool,pilot_ids:&[Value],profile:&str,base:&str,bore_ids:&[Value])->Vec<Value>{
    let mut ids=disabled_options(hub_on,hub_ids,pilot_on,pilot_ids);
    if profile==base {ids.extend(bore_ids.iter().cloned());}ids
}
// Permit a structural edit before later, independently recorded wheel groups,
// but not before an arbitrary downstream feature. No body or feature is deleted.
// Accept fixed native moves of independent, recorded wheel bodies only.
// Keep native Move definitions intact and validate the selected wheel in its
// local frame when tilted. Independent wheels must remain unchanged.
// Reject references, copies and expressions.
fn literal_coordinate(v:&Value,unit:&str)->Option<f64>{
    let x=if let Some(n)=v.as_f64(){n}else{
        let text=v.as_str()?.trim();
        text.strip_suffix(unit).unwrap_or(text).trim().parse::<f64>().ok()?
    };
    if x.is_finite(){Some(x)}else{None}
}
fn absent_or_empty(v:&Value)->bool{v.is_null()||v.as_array().is_some_and(|a|a.is_empty())}
fn fixed_vector(v:&Value,unit:&str)->Option<[f64;3]>{
    let a=v.as_array()?;
    if a.len()!=3{return None;}
    Some([literal_coordinate(&a[0],unit)?,literal_coordinate(&a[1],unit)?,literal_coordinate(&a[2],unit)?])
}
// A fixed native Move rotates about its origin first, then translates.
#[derive(Clone,Debug,PartialEq)]
struct FixedMove { shift:[f64;3], origin:[f64;3], axis:[f64;3], angle:f64 }
impl FixedMove {
    fn point(&self,p:[f64;3])->[f64;3]{
        if self.angle==0.0{return std::array::from_fn(|i|p[i]+self.shift[i]);}
        let a=self.axis;
        let v:[f64;3]=std::array::from_fn(|i|p[i]-self.origin[i]);
        let dot=a[0]*v[0]+a[1]*v[1]+a[2]*v[2];
        let cross=[a[1]*v[2]-a[2]*v[1],a[2]*v[0]-a[0]*v[2],a[0]*v[1]-a[1]*v[0]];
        let (sn,cs)=self.angle.to_radians().sin_cos();
        std::array::from_fn(|i|self.origin[i]+self.shift[i]+v[i]*cs+cross[i]*sn+a[i]*dot*(1.0-cs))
    }
}
fn transformed_point(moves:&[FixedMove],p:[f64;3])->[f64;3]{moves.iter().fold(p,|q,m|m.point(q))}
fn checked_move(row:&Value,selected:&str,earlier:&[String],later:&[String])->Result<(Value,Option<FixedMove>,String),PluginError>{
    let blocked=|reason:&str|invalid("timeline",format!("Move {}: {}. Use Create separate variant.",row["id"],reason));
    if row["suppressed"]==true||row["rolled_back"]==true||has_error(row){return Err(blocked("inactive or failed feature"));}
    let detail=reply("timeline.inspect",json!({"feature":row["id"]}))?;
    let def=&detail["definition"];
    if detail["id"]!=row["id"]||detail["type"]!="move"||detail["suppressed"]!=false||detail["rolled_back"]!=false||has_error(&detail)||!def.is_object()||!absent_or_empty(&detail["omitted"])||!detail["pick_names"].is_null(){return Err(blocked("incomplete or referenced Move definition"));}
    let bodies=def["bodies"].as_array().ok_or_else(||blocked("missing Move body list"))?;
    if bodies.len()!=1{return Err(blocked("only single-wheel moves are supported"));}
    let target=bodies[0].as_str().ok_or_else(||blocked("invalid Move body name"))?;
    if target!=selected&&!earlier.iter().chain(later.iter()).any(|n|n==target){return Err(blocked("target is not a verified independent Ball Chain Lab wheel"));}
    if (!def["copy"].is_null()&&def["copy"]!=false)||!def["rotate_about"].is_null()||
        !absent_or_empty(&def["carry"])||!absent_or_empty(&def["leave"])||!absent_or_empty(&def["copy_frames"]){
        return Err(blocked("copies, referenced rotations or construction moves are unsupported"));
    }
    let angle=if def["angle"].is_null(){0.0}else{literal_coordinate(&def["angle"],"deg").ok_or_else(||blocked("rotation angle is not a literal"))?};
    let origin=if def["origin"].is_null(){[0.0;3]}else{fixed_vector(&def["origin"],"mm").ok_or_else(||blocked("rotation origin is not fixed"))?};
    let mut axis=[0.0,0.0,1.0];
    if angle!=0.0{
        let value=def.get("rotate_axis").filter(|v|!v.is_null()).unwrap_or(&def["axis"]);
        if !value.is_null(){axis=fixed_vector(value,"").ok_or_else(||blocked("rotation axis is not fixed"))?;}
        let norm=axis.iter().map(|x|x*x).sum::<f64>().sqrt();
        if !norm.is_finite()||norm<=1e-12{return Err(blocked("rotation axis is zero or invalid"));}
        for x in &mut axis{*x/=norm;}
    }
    let shift=fixed_vector(&def["translate"],"mm").ok_or_else(||blocked("translation is not a literal XYZ vector"))?;
    let motion=if target==selected{Some(FixedMove{shift,origin,axis,angle})}else{None};
    Ok((json!({"id":row["id"],"definition":def}),motion,target.to_owned()))
}
fn structural_scope(doc:&Value,owned:&[Value],name:&str)->Result<(Vec<String>,Vec<Value>,Vec<FixedMove>),PluginError>{
    let rr=rows(doc)?;
    let first=rr.iter().position(|f|owned.contains(&f["id"])).ok_or_else(||invalid("timeline","The wheel history is missing."))?;
    let last=rr.iter().rposition(|f|owned.contains(&f["id"])).unwrap();
    if rr.iter().any(|f|f["rolled_back"]==true)||rr[first..=last].iter().any(|f|!owned.contains(&f["id"]))||last-first+1!=owned.len(){
        return Err(invalid("timeline","Structural edits require an uninterrupted wheel group and history at the end. Use Create separate variant."));
    }
    if last+1==rr.len(){return Ok((Vec::new(),Vec::new(),Vec::new()));}
    let data=reply("storage.get",json!({}))?;
    let wheels=data["document"]["wheels"].as_object().ok_or_else(||invalid("timeline","Later history is not owned by independent Ball Chain Lab wheels."))?;
    // A native Move may target a wheel created before the selected wheel,
    // even when that Move itself occurs later in history. Verify its complete
    // recorded group before admitting it as an independent body.
    let mut earlier:Vec<String>=Vec::new();
    for (other,record) in wheels {
        if other.as_str()==name||!body_exists(doc,other){continue;}
        let Some(ids)=record["feature_ids"].as_array() else{continue;};
        let count=ids.len();
        if count>0&&rr[..first].windows(count).any(|group|group.iter().all(|r|ids.contains(&r["id"])&&(!has_error(r)||r["suppressed"]==true))&&ids.iter().all(|id|group.iter().any(|r|r["id"]==*id)))&&
            doc["timeline_folders"].as_array().is_some_and(|fs|fs.iter().any(|g|g["id"]==record["folder_id"]&&g["features"].as_array().is_some_and(|xs|xs.len()==count&&ids.iter().all(|id|xs.contains(id))))) {
            earlier.push(other.clone());
        }
    }
    let mut touched_earlier:Vec<String>=Vec::new();
    let mut later:Vec<String>=Vec::new();let mut moves=Vec::new();let mut motion=Vec::new();let mut pos=last+1;
    while pos<rr.len(){
        let mut found:Option<(&String,&Value)>=None;
        for (other,record) in wheels {
            if other.as_str()==name||later.contains(other)||!body_exists(doc,other){continue;}
            if record["feature_ids"].as_array().is_some_and(|ids|ids.contains(&rr[pos]["id"])) {
                if found.is_some(){return Err(invalid("timeline","Ambiguous ownership of a later wheel feature."));}
                found=Some((other,record));
            }
        }
        let (other,record)=match found{
            Some(pair)=>pair,
            None=>{
                let kind=rr[pos]["type"].as_str().unwrap_or("").to_ascii_lowercase();
                if !["move","movefeature","move/copy","move / copy"].contains(&kind.as_str()){
                    return Err(invalid("timeline","Unmanaged features follow this wheel. Structural edits are blocked to protect downstream geometry. Use Create separate variant."));
                }
                let (definition,transform,target)=checked_move(&rr[pos],name,&earlier,&later)?;
                if earlier.contains(&target)&&!touched_earlier.contains(&target){touched_earlier.push(target);}
                if let Some(transform)=transform{motion.push(transform);}
                moves.push(definition);pos+=1;continue;
            }
        };
        let ids=record["feature_ids"].as_array().unwrap();let count=ids.len();
        if count==0||pos+count>rr.len()||rr[pos..pos+count].iter().any(|r|!ids.contains(&r["id"])||has_error(r)&&r["suppressed"]!=true)||!doc["timeline_folders"].as_array().is_some_and(|fs|fs.iter().any(|g|g["id"]==record["folder_id"]&&g["features"].as_array().is_some_and(|xs|xs.len()==count&&ids.iter().all(|id|xs.contains(id))))) {
            return Err(invalid("timeline","A later wheel group is incomplete or has a failed feature. Use Create separate variant."));
        }
        later.push(other.clone());pos+=count;
    }
    // Include earlier moved wheels in the same before/after geometry checks.
    later.extend(touched_earlier);
    Ok((later,moves,motion))
}
// Start at the selected wheel's next optional feature, or immediately after
// its last feature (before any later independent wheel). Return to the end
// before checking folder membership and the complete design.
fn begin_insert(doc:&Value,owned:&[Value],anchors:&[Value])->Result<bool,PluginError>{
    let rr=rows(doc)?;
    let end=rr.iter().rposition(|f|owned.contains(&f["id"])).ok_or_else(||invalid("timeline","Missing insertion anchor."))?+1;
    let pos=rr.iter().position(|f|anchors.contains(&f["id"])).unwrap_or(end);
    if pos<rr.len(){call("timeline.roll_to",json!({"position":pos}))?;Ok(true)}else{Ok(false)}
}
fn end_insert(rolled:bool)->Result<(),PluginError>{if rolled{call("timeline.roll_to",json!({}))?;}Ok(())}
fn verify_option_order(doc:&Value,hub:&[Value],bore:&[Value],pilot:&[Value])->Result<(),PluginError>{
    let rr=rows(doc)?;
    for (up,down) in [(hub,bore),(hub,pilot),(bore,pilot)] {
        if let (Some(a),Some(b))=(rr.iter().rposition(|f|up.contains(&f["id"])),rr.iter().position(|f|down.contains(&f["id"]))) {
            if a>=b{return Err(invalid("timeline","The hub must precede the bore correction and the radial pilot. Use Create separate variant for an incompatible history."));}
        }
    }Ok(())
}
fn closed_measure(name:&str)->Result<Value,PluginError>{
    let m=reply("inspect.measure",json!({"bodies":[name]}))?;
    let b=m["bodies"].as_array().and_then(|a|a.first()).ok_or_else(||invalid("geometry","Missing body measurement."))?;
    if b["closed"]!=true||!b["volume_mm3"].as_f64().is_some_and(|x|x.is_finite()&&x>0.0){return Err(invalid("geometry",format!("{} is not a measurable closed solid.",name)));}
    for k in ["min","max"]{for i in 0..3{if !b["bbox"][k][i].as_f64().is_some_and(|x|x.is_finite()){return Err(invalid("geometry","Missing body bounds."));}}}
    Ok(b.clone())
}
// Read the wheel at the end of its owned history, before any native Moves.
// Always restore the timeline before propagating a measurement error.
fn local_measure(doc:&Value,owned:&[Value],name:&str)->Result<Value,PluginError>{
    let rolled=begin_insert(doc,owned,&[])?;
    let result=closed_measure(name);
    end_insert(rolled)?;
    result
}
fn measurement_point(v:&Value)->Result<[f64;3],PluginError>{
    fixed_vector(v,"mm").ok_or_else(||invalid("geometry","Missing finite measurement coordinates."))
}
fn verify_local_height(b:&Value,s:&Spec)->Result<(),PluginError>{
    let zmin=b["bbox"]["min"][2].as_f64().unwrap();
    let zmax=b["bbox"]["max"][2].as_f64().unwrap();
    if zmin.abs()>0.05||(zmax-zmin-s.w-s.hub_h).abs()>0.05{
        return Err(invalid("geometry","The wheel has an unexpected local base or axial height."));
    }
    Ok(())
}
// A rigid Move preserves volume and maps the centre of mass by exactly its
// ordered native transforms. World bounds must fit the transformed local
// box (not equal it: a rotated cylinder does not fill the box corners).
fn verify_rigid_measure(local:&Value,world:&Value,motion:&[FixedMove])->Result<(),PluginError>{
    let volume=local["volume_mm3"].as_f64().unwrap();
    if (world["volume_mm3"].as_f64().unwrap()-volume).abs()>0.05_f64.max(volume*0.0001){
        return Err(invalid("geometry","The positioned wheel changed volume during a rigid Move."));
    }
    let expected=transformed_point(motion,measurement_point(&local["center_of_mass"])?);
    let actual=measurement_point(&world["center_of_mass"])?;
    if (0..3).any(|i|!expected[i].is_finite()||(actual[i]-expected[i]).abs()>0.05){
        return Err(invalid("geometry","The wheel centre does not match the recorded rigid placement."));
    }
    let lo=measurement_point(&local["bbox"]["min"])?;let hi=measurement_point(&local["bbox"]["max"])?;
    let mut lower=[f64::INFINITY;3];let mut upper=[f64::NEG_INFINITY;3];
    for mask in 0..8{
        let p=transformed_point(motion,std::array::from_fn(|i|if mask&(1<<i)==0{lo[i]}else{hi[i]}));
        for i in 0..3{lower[i]=lower[i].min(p[i]);upper[i]=upper[i].max(p[i]);}
    }
    let wl=measurement_point(&world["bbox"]["min"])?;let wh=measurement_point(&world["bbox"]["max"])?;
    if (0..3).any(|i|!lower[i].is_finite()||!upper[i].is_finite()||wl[i]<lower[i]-0.1||wh[i]>upper[i]+0.1){
        return Err(invalid("geometry","The wheel bounds do not fit the recorded rigid placement."));
    }
    Ok(())
}
fn verify_unchanged_measure(name:&str,old:&Value)->Result<(),PluginError>{
    let new=closed_measure(name)?;
    let vol=old["volume_mm3"].as_f64().unwrap();
    if (new["volume_mm3"].as_f64().unwrap()-vol).abs()>0.01_f64.max(vol*1e-7){return Err(invalid("geometry",format!("An independent wheel changed volume: {name}")));}
    for k in ["min","max"]{for i in 0..3{if (new["bbox"][k][i].as_f64().unwrap()-old["bbox"][k][i].as_f64().unwrap()).abs()>0.001{return Err(invalid("geometry",format!("An independent wheel changed bounds: {name}")));}}}Ok(())
}
fn same_body_names(before:&Value,after:&Value)->bool{
    match (before["bodies"].as_array(),after["bodies"].as_array()){
        (Some(a),Some(b))=>a.len()==b.len()&&a.iter().all(|x|b.contains(x)), _=>false
    }
}
fn param_name(prefix:&str,key:&str)->String{format!("{prefix}_{key}")}
fn unique_prefix(doc:&Value,name:&str)->String{
    let mut hash=2166136261u32;for b in name.bytes(){hash=(hash^b as u32).wrapping_mul(16777619);}
    let base=format!("BCL_{hash:08X}");let text=doc.to_string().to_ascii_lowercase();
    for i in 1..=10000 {let p=if i==1{base.clone()}else{format!("{base}_{i}")};if !text.contains(&format!("{}_",p.to_ascii_lowercase())){return p;}}
    format!("{base}_overflow")
}
fn mm(x:f64)->String{format!("{x:.12} mm")}
// A dormant D correction (or the original D cut under a round override)
// still owns its parameter expressions. Keep them mathematically valid even
// when the hidden flat-span input is irrelevant to a round bore.
fn effective_flat(s:&Spec)->f64{
    if s.profile=="round"&&(s.flat_span<=s.shaft/2.0||s.flat_span>=s.shaft){0.9*s.shaft}else{s.flat_span}
}
fn primary(s:&Spec)->Vec<(&'static str,String,&'static str)>{vec![
    ("pitch",mm(s.report["pitch"].as_f64().unwrap_or(6.0)),"mm"),("count",s.n.to_string(),""),
    ("bead",mm(s.d),"mm"),("clear",mm(s.t),"mm"),("cord",mm(s.report["cord_diameter"].as_f64().unwrap_or(1.8)),"mm"),
    ("width",mm(s.w),"mm"),("shaft",mm(s.shaft),"mm"),("fit",mm(s.fit),"mm"),
    ("hub_d",mm(s.hub_d),"mm"),("hub_h",mm(s.hub_h),"mm"),("flat_span",mm(effective_flat(s)),"mm"),("screw_d",mm(s.screw_d),"mm")
]}
// Empirical family for the measured 4.5 / 12.05 / 1.8 textile chain only.
// Hold the radial correction to the arc-pitch model constant, calibrated at N=8.
// Other counts are hypotheses pending physical testing.
// Empirical offset scaled with bead diameter; not a universal pitch law.
// At the measured reference dimensions this is identical to v0.5.1.
fn textile_radius(n:u32,p:f64,d:f64)->f64 {
    n as f64*p/(2.0*PI) + (14.515-8.0*12.05/(2.0*PI))*d/4.5
}
fn create_params(s:&Spec,prefix:&str,reference:bool)->Result<(),PluginError>{
    for (key,value,unit) in primary(s){call("parameters.change",json!({"name":param_name(prefix,key),"expression":value,"unit":unit,"comment":format!("Ball Chain Lab / {} / {}",s.name,key)}))?;}
    let p=|k:&str|param_name(prefix,k);
    let defs=[("radius",format!("{} / (2 * sin(180 deg / {}))",p("pitch"),p("count"))),("bore",format!("{} + {}",p("shaft"),p("fit"))),("pocket",format!("{} + 2 * {}",p("bead"),p("clear"))),("groove",format!("{} + 2 * {}",p("cord"),p("clear"))),("depth",format!("{} * (1 - cos(180 deg / {})) + {} / 2 + {}",p("radius"),p("count"),p("cord"),p("clear")))];
    for (key,value) in defs {
        let value=if reference {match key {"radius"=>format!("{} * {} / 6.283185307179586 - {} * 0.183897003124158",p("count"),p("pitch"),p("bead")),"groove"=>p("cord"),"depth"=>p("cord"),_=>value}} else {value};
        call("parameters.change",json!({"name":p(key),"expression":value,"unit":"mm","comment":format!("Ball Chain Lab derived / {}",key)}))?;
    }
    if reference {call("parameters.change",json!({"name":p("textile_pocket_radius"),"expression":format!("{} + {} / 900",p("radius"),p("bead")),"unit":"mm","comment":"Textile pocket center radius"}))?;}
    if s.profile=="d-flat" {
        call("parameters.change",json!({"name":p("flat_x"),"expression":format!("{} + {} - {} / 2",p("flat_span"),p("fit"),p("bore")),"unit":"mm"}))?;
        call("parameters.change",json!({"name":p("flat_y"),"expression":format!("sqrt(({} / 2)^2 - {}^2)",p("bore"),p("flat_x")),"unit":"mm"}))?;
    }
    Ok(())
}
fn full_config(v:&Value,name:&str)->Value{
    // Canonical saved defaults plus submitted fields; persist only declared inputs.
    let manifest:Value=serde_json::from_str(include_str!("../ball-chain-lab/plugin.json")).expect("bundled manifest");
    let props=manifest["runtime"]["entries"].as_array().unwrap().iter().find(|e|e["name"]=="generate").unwrap()["input_schema"]["properties"].as_object().unwrap();
    let mut out=serde_json::Map::new();for (k,schema) in props {if let Some(x)=v.get(k).or_else(||schema.get("default")){out.insert(k.clone(),x.clone());}}
    out.insert("body_name".into(),json!(name));Value::Object(out)
}
fn stored(name:&str)->Result<Value,PluginError>{
    let data=reply("storage.get",json!({}))?;
    let rec=&data["document"]["wheels"][name];
    if !rec.is_object(){return Err(invalid("body_name","This body has no editable Ball Chain Lab record. Select an original wheel created with v0.3.0 or later. Native copies and legacy bodies are not independently editable; the model is unchanged."));}Ok(rec.clone())
}
fn save_record(name:&str,record:Value)->Result<(),PluginError>{
    let mut wheels=serde_json::Map::new();wheels.insert(name.to_string(),record);
    call("storage.patch",json!({"patch":{"wheels":wheels}}))
}
fn cut_pilot(name:&str,prefix:&str)->Result<(),PluginError>{
    let p=|k:&str|param_name(prefix,k);
    call("solid.cylinder",json!({"diameter":p("screw_d"),"height":format!("{} / 2 + 1 mm",p("hub_d")),"base":[format!("{} / 2 + 1 mm",p("hub_d")),0,format!("{} + {} / 2",p("width"),p("hub_h"))],"axis":[-1,0,0],"operation":"cut","targets":[name],"name":format!("{name}-Set screw pilot")}))
}
fn generate(s:&Spec,v:&Value)->Result<(String,usize),PluginError>{
    let reference=s.textile;
    check_spec(s)?;
    let history=inspect()?;let before_ids=feature_ids(&history)?;
    let name=available_name(&history,&s.name).ok_or_else(||invalid("body_name","No unused wheel name found. Choose another name."))?;
    let prefix=unique_prefix(&history,&name);create_params(s,&prefix,reference)?;let p=|k:&str|param_name(&prefix,k);
    let z=format!("{} / 2",p("width"));let length=format!("{} + {} + 2 mm",p("width"),if s.hub_h>0.0{p("hub_h")}else{"0 mm".into()});
    control::progress(0.1,"Creating parametric wheel blank");
    call("solid.cylinder",json!({"radius":p("radius"),"height":p("width"),"base":[0,0,0],"operation":"new","body_name":name,"name":format!("{name}-Blank")}))?;
    if s.hub_h>0.0 {call("solid.cylinder",json!({"diameter":p("hub_d"),"height":format!("{} + 0.1 mm",p("hub_h")),"base":[0,0,format!("{} - 0.1 mm",p("width"))],"operation":"join","targets":[name],"name":format!("{name}-Hub")}))?;}
    if s.profile=="round" {call("solid.cylinder",json!({"diameter":p("bore"),"height":length,"base":[0,0,-1],"operation":"cut","targets":[name],"name":format!("{name}-Shaft bore")}))?;}
    else {
        let sketch=format!("{name}-D-bore-profile");
        call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,-1],"x_dir":[1,0,0],"y_dir":[0,1,0]}}))?;
        // Separate fixed expression points with stable returned IDs; reuse those points to close the contour.
        let mut points=Vec::new();
        for at in [json!([p("flat_x"),p("flat_y")]),json!([p("flat_x"),format!("-{}",p("flat_y"))]),json!([format!("-{} / 2",p("bore")),0])] {
            let out=reply("sketch.point",json!({"point":at}))?;
            let id=out["created"]["points"].as_array().and_then(|a|a.last()).and_then(Value::as_str).ok_or_else(||invalid("shaft_profile","The CAD host did not return a D-profile point ID."))?;points.push(id.to_string());
        }
        call("sketch.arc.three_point",json!({"start":points[0],"end":points[1],"through":points[2]}))?;
        call("sketch.line",json!({"points":[points[1],points[0]]}))?;
        call("sketch.finish",json!({}))?;
        call("solid.extrude",json!({"sketch":sketch,"distance":length,"operation":"cut","targets":[name],"name":format!("{name}-D bore")}))?;
    }
    if control::cancelled(){return Err(PluginError::Cancelled);}
    let seed=format!("{name}-Bead pocket");
    call("solid.sphere",json!({"diameter":p("pocket"),"center":[p(if reference {"textile_pocket_radius"}else{"radius"}),0,z],"operation":"cut","targets":[name],"name":seed}))?;
    control::progress(0.45,"Patterning bead pockets");
    call("solid.pattern.circular",json!({"features":[seed],"axis":"Z","count":p("count"),"angle":"360 deg"}))?;
    let sketch=format!("{name}-Cord-groove");
    call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,0,1]}}))?;
    call("sketch.rectangle.two_point",json!({"p0":[format!("{} - {}",p("radius"),p("depth")),format!("({} - {}) / 2",p("width"),p("groove"))],"p1":[format!("{} + 1 mm",p("radius")),format!("({} + {}) / 2",p("width"),p("groove"))]}))?;
    call("sketch.finish",json!({}))?;
    call("solid.revolve",json!({"sketch":sketch,"axis":"Z","angle":360,"operation":"cut","targets":[name],"name":format!("{name}-Open cord groove")}))?;
    if s.screw {cut_pilot(&name,&prefix)?;}
    let after=inspect()?;let owned:Vec<Value>=feature_ids(&after)?.into_iter().filter(|id|!before_ids.contains(id)).collect();
    if owned.is_empty()||!body_exists(&after,&name){return Err(invalid("geometry","The generated wheel or its feature IDs could not be verified."));}
    verify_features(&history,&after,&owned)?;
    let folder_name=format!("{name} - Ball Chain Lab");
    call("timeline.group",json!({"name":folder_name,"features":owned}))?;
    let grouped=inspect()?;
    let folder=grouped["timeline_folders"].as_array().and_then(|a|a.iter().find(|f|f["name"].as_str()==Some(folder_name.as_str())&&f["features"].as_array().is_some_and(|ids|owned.iter().all(|id|ids.contains(id))))).ok_or_else(||invalid("timeline","The host did not confirm the wheel feature folder. Generation was cancelled to avoid a partial result."))?;
    {
        let config=full_config(v,&name);
        save_record(&name,json!({"format":1,"prefix":prefix,"feature_ids":owned,"folder_id":folder["id"],"config":config,"report":s.report}))?;
        let last=full_config(v,&s.name);user_storage::set("last-wheel",&last.to_string())?;
    }
    control::progress(1.0,"Wheel generated");Ok((name,owned.len()))
}
fn topology_changes(old:&Spec,new:&Spec)->Vec<&'static str>{
    let mut changes=Vec::new();
    if old.textile!=new.textile {changes.push("geometry model (create separate variant)");}
    if old.profile!=new.profile {changes.push("bore profile");}
    if (old.hub_h>0.0)!=(new.hub_h>0.0) {changes.push("hub enabled/disabled");}
    if old.screw!=new.screw {changes.push("radial pilot enabled/disabled");}
    changes
}
fn edit_action(v:&Value)->Result<&str,PluginError>{
    let action=string(v,"edit_action","update")?;
    if !["update","variant"].contains(&action){return Err(invalid("edit_action","Choose Existing wheel or Create separate variant."));} Ok(action)
}
fn add_annular_hub(name:&str,prefix:&str,base:&str,before:&Value,owned:&mut Vec<Value>,folder:&Value,anchors:&[Value])->Result<Vec<Value>,PluginError>{
    let p=|k:&str|param_name(prefix,k);
    let sketch=format!("{name}-Hub-profile");
    let feature=format!("{name}-Hub extension");
    let fill_sketch=format!("{name}-Hub-D-fill-profile");let fill_feature=format!("{name}-Hub D-flat material");
    if rows(before)?.iter().any(|f|[&sketch,&feature,&fill_sketch,&fill_feature].iter().any(|n|f["name"].as_str()==Some(n.as_str()))){
        return Err(invalid("hub_h","A feature already uses the reserved hub name."));
    }
    if folder.is_null(){return Err(invalid("timeline","The wheel's feature folder is missing."));}
    // The annular section starts 0.1 mm inside the wheel to provide a volumetric
    // overlap for Join. The existing through-bore remains open; no new bore cut.
    let ids_before=feature_ids(before)?;
    let rolled=begin_insert(before,owned,anchors)?;
    call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,0,1]}}))?;
    call("sketch.rectangle.two_point",json!({"p0":[format!("{} / 2",p("bore")),format!("{} - 0.1 mm",p("width"))],"p1":[format!("{} / 2",p("hub_d")),format!("{} + {}",p("width"),p("hub_h"))]}))?;
    call("sketch.finish",json!({}))?;
    call("solid.revolve",json!({"sketch":sketch,"axis":"Z","angle":360,"operation":"join","targets":[name],"name":feature}))?;
    // The annular Join has a round inner wall. For a native D bore, extend
    // its original flat material into the new hub before any round override.
    if base=="d-flat"{join_d_segment(name,prefix,&fill_sketch,&fill_feature,&format!("{} + {}",p("width"),p("hub_h")))?;}
    end_insert(rolled)?;
    let after=inspect()?;
    let added:Vec<Value>=feature_ids(&after)?.into_iter().filter(|id|!ids_before.contains(id)).collect();
    let expected=if base=="d-flat"{4}else{2};
    if added.len()!=expected || hub_features(&after,&added,name)?.len()!=expected {return Err(invalid("hub_h","The host did not return the expected hub sketch and revolve features."));}
    verify_features(before,&after,&added)?;
    call("timeline.move_to_group",json!({"features":added,"group":folder}))?;
    owned.extend(added.iter().cloned());
    let grouped=inspect()?;
    if !grouped["timeline_folders"].as_array().is_some_and(|fs|fs.iter().any(|f|f["id"]==*folder && f["features"].as_array().is_some_and(|ids|owned.iter().all(|id|ids.contains(id))))){
        return Err(invalid("timeline","The host did not confirm the updated wheel folder."));
    }
    Ok(added)
}
fn add_pilot(name:&str,prefix:&str,before:&Value,owned:&mut Vec<Value>,folder:&Value)->Result<Vec<Value>,PluginError>{
    let feature=format!("{name}-Set screw pilot");
    if rows(before)?.iter().any(|f|f["name"].as_str()==Some(feature.as_str())){return Err(invalid("screw","A feature already uses the reserved radial pilot name."));}
    if folder.is_null(){return Err(invalid("timeline","The wheel's feature folder is missing."));}
    let ids_before=feature_ids(before)?;
    let rolled=begin_insert(before,owned,&[])?;
    cut_pilot(name,prefix)?;
    end_insert(rolled)?;
    let after=inspect()?;
    let added:Vec<Value>=feature_ids(&after)?.into_iter().filter(|id|!ids_before.contains(id)).collect();
    if added.len()!=1 || pilot_features(&after,&added,name)?.len()!=1 {return Err(invalid("screw","The host did not return the expected radial pilot feature."));}
    verify_features(before,&after,&added)?;
    call("timeline.move_to_group",json!({"features":added,"group":folder}))?;
    owned.extend(added.iter().cloned());
    let grouped=inspect()?;
    if !grouped["timeline_folders"].as_array().is_some_and(|fs|fs.iter().any(|f|f["id"]==*folder && f["features"].as_array().is_some_and(|ids|owned.iter().all(|id|ids.contains(id))))){
        return Err(invalid("timeline","The host did not confirm the updated wheel folder."));
    }
    Ok(added)
}
// A D-flat material correction is a circular segment with a 0.05 mm
// radial overlap into the existing wall, not a second body. Its arc lies
// strictly inside the hub and pocket/groove walls.
fn check_fill_wall(s:&Spec)->Result<(),PluginError>{
    let bore_r=(s.shaft+s.fit)/2.0;
    let groove_r=s.r-s.report["cord_groove_min_depth_below_pitch_radius"].as_f64().unwrap_or(0.0);
    if s.r-s.d/2.0-s.t<=bore_r+0.05||groove_r<=bore_r+0.05||(s.hub_h>0.0&&s.hub_d/2.0<=bore_r+0.05){
        return Err(invalid("shaft_profile","D-flat material correction needs more than 0.05 mm of surrounding wall. Increase the wheel or hub diameter."));
    }Ok(())
}
// Join the circular segment using the same tested sketch primitives as 0.3.5.
fn join_d_segment(name:&str,prefix:&str,sketch:&str,feature:&str,height:&str)->Result<(),PluginError>{
    let p=|k:&str|param_name(prefix,k);
        call("sketch.create",json!({"name":sketch,"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,1,0]}}))?;
        let r=format!("({} / 2 + 0.05 mm)",p("bore"));
        let x=format!("({} + {} - {} / 2)",p("flat_span"),p("fit"),p("bore"));
        let y=format!("sqrt({r}^2 - {x}^2)");
        let mut points=Vec::new();
        for at in [json!([x,y]),json!([x,format!("-({y})")]),json!([r,0])] {
            let out=reply("sketch.point",json!({"point":at}))?;
            let id=out["created"]["points"].as_array().and_then(|a|a.last()).and_then(Value::as_str).ok_or_else(||invalid("shaft_profile","The CAD host did not return a D-fill point ID."))?;points.push(id.to_string());
        }
        call("sketch.arc.three_point",json!({"start":points[0],"end":points[1],"through":points[2]}))?;
        call("sketch.line",json!({"points":[points[1],points[0]]}))?;
        call("sketch.finish",json!({}))?;
        call("solid.extrude",json!({"sketch":sketch,"distance":height,"operation":"join","targets":[name],"name":feature}))?;
    Ok(())
}
fn add_bore_override(name:&str,prefix:&str,base:&str,before:&Value,owned:&mut Vec<Value>,folder:&Value,pilot_ids:&[Value])->Result<Vec<Value>,PluginError>{
    if folder.is_null(){return Err(invalid("timeline","The wheel's feature folder is missing."));}
    let p=|k:&str|param_name(prefix,k);
    let reserved=[format!("{name}-D-fill-profile"),format!("{name}-D-flat material"),format!("{name}-Round bore override")];
    if rows(before)?.iter().any(|f|reserved.iter().any(|n|f["name"].as_str()==Some(n.as_str()))){return Err(invalid("shaft_profile","A feature already uses a reserved bore correction name."));}
    let ids_before=feature_ids(before)?;
    // Insert before a recorded pilot, including a suppressed one. A pilot
    // must always cut AFTER any D-flat material has been restored.
    let rolled=begin_insert(before,owned,pilot_ids)?;
    let height=format!("{} + {}",p("width"),p("hub_h"));
    if base=="round" {
        join_d_segment(name,prefix,&reserved[0],&reserved[1],&height)?;
    }else{
        call("solid.cylinder",json!({"diameter":p("bore"),"height":format!("{height} + 2 mm"),"base":[0,0,-1],"operation":"cut","targets":[name],"name":reserved[2]}))?;
    }
    end_insert(rolled)?;
    let after=inspect()?;
    let added:Vec<Value>=feature_ids(&after)?.into_iter().filter(|id|!ids_before.contains(id)).collect();
    let mut total=owned.clone();total.extend(added.iter().cloned());
    let (actual,recognized)=bore_features(&after,&total,name)?;
    let expected_len=if base=="round"{2}else{1};
    if actual!=base||added.len()!=expected_len||recognized!=added{return Err(invalid("shaft_profile","The host did not return the expected bore correction features."));}
    verify_features(before,&after,&added)?;
    call("timeline.move_to_group",json!({"features":added,"group":folder}))?;
    owned.extend(added.iter().cloned());
    let grouped=inspect()?;
    if !grouped["timeline_folders"].as_array().is_some_and(|fs|fs.iter().any(|f|f["id"]==*folder&&f["features"].as_array().is_some_and(|ids|owned.iter().all(|id|ids.contains(id))))){return Err(invalid("timeline","The host did not confirm the updated wheel folder."));}
    Ok(added)
}
fn update(s:&Spec,v:&Value)->Result<String,PluginError>{
    check_spec(s)?;
    let name=&s.name;let rec=stored(name)?;let before=inspect()?;
    if !body_exists(&before,name){return Err(invalid("body_name","The saved wheel body no longer exists."));}
    let mut owned=rec["feature_ids"].as_array().ok_or_else(||invalid("body_name","Missing wheel feature identities."))?.clone();
    if owned.is_empty(){return Err(invalid("body_name","Missing wheel feature identities."));}
    let old_textile=rec["report"]["geometry_model"]=="textile";
    let old=calculate_model(&rec["config"],Some(old_textile))?;
    let mut hub_ids=hub_features(&before,&owned,name)?;
    let old_on=old.hub_h>0.0; let new_on=s.hub_h>0.0;
    if old_on && hub_ids.is_empty(){return Err(invalid("hub_h","The saved hub is enabled but its feature is missing."));}
    let mut pilot_ids=pilot_features(&before,&owned,name)?;
    if old.screw && pilot_ids.is_empty(){return Err(invalid("screw","The saved pilot is enabled but its feature is missing."));}
    let (base,mut bore_ids)=bore_features(&before,&owned,name)?;
    if old.profile!=base&&bore_ids.is_empty(){return Err(invalid("shaft_profile","The saved bore correction is missing."));}
    verify_feature_states(&before,&before,&owned,&disabled_with_bore(old_on,&hub_ids,old.screw,&pilot_ids,&old.profile,base,&bore_ids))?;
    if edit_action(v)?=="variant" {
        let (actual,_)=generate(s,v)?;
        return Ok(actual);
    }
    if old.textile!=s.textile {return Err(invalid("preset","Changing the wheel geometry model requires Create separate variant. The original remains unchanged."));}
    let toggle=old_on!=new_on;
    let structural=toggle||old.screw!=s.screw||old.profile!=s.profile;
    let (later,moves,motion)=if structural{structural_scope(&before,&owned,name)?}else{(Vec::new(),Vec::new(),Vec::new())};
    let rotated=motion.iter().any(|m|m.angle!=0.0);
    let shift=transformed_point(&motion,[0.0;3]);
    let placed_before=if !moves.is_empty(){Some(closed_measure(name)?)}else{None};
    let local_before=if rotated{
        let local=local_measure(&before,&owned,name)?;
        verify_local_height(&local,&old)?;
        let world=placed_before.as_ref().ok_or_else(||invalid("geometry","Missing positioned wheel measurement."))?;
        verify_unchanged_measure(name,world)?;
        verify_rigid_measure(&local,world,&motion)?;
        Some(local)
    }else{
        if let Some(b)=&placed_before {
            if (b["bbox"]["min"][2].as_f64().unwrap()-shift[2]).abs()>0.05{
                return Err(invalid("timeline","The recorded translation does not match the wheel placement. Use Create separate variant."));
            }
        }
        None
    };
    verify_option_order(&before,&hub_ids,&bore_ids,&pilot_ids)?;
    // D material must have an overlap into the surrounding wall. A native
    // D-bore hub added in this release also owns a D segment (four features).
    if (base=="round"&&s.profile=="d-flat")||(base=="d-flat"&&new_on&&(hub_ids.is_empty()||hub_ids.len()==4)){check_fill_wall(s)?;}
    let mut later_measurements=Vec::new();
    for other in &later {later_measurements.push((other.clone(),closed_measure(other)?));}
    let prefix=rec["prefix"].as_str().ok_or_else(||invalid("body_name","Missing wheel parameter namespace."))?;
    // Suspend downstream optional features in reverse order. Then apply all
    // dimensions once and restore/create them in geometric dependency order.
    // The host plugin edit transaction is responsible for rolling back failures.
    if structural&&old.screw {call("timeline.suppress",json!({"features":pilot_ids,"suppressed":true}))?;}
    if structural&&old.profile!=base {call("timeline.suppress",json!({"features":bore_ids,"suppressed":true}))?;}
    if toggle&&!new_on {call("timeline.suppress",json!({"features":hub_ids,"suppressed":true}))?;}
    let changes:serde_json::Map<String,Value>=primary(s).into_iter().map(|(key,value,_)|(param_name(prefix,key),json!(value))).collect();
    control::progress(0.3,"Rebuilding wheel parameters");
    call("parameters.change",json!({"changes":changes}))?;
    if toggle&&new_on {
        control::progress(0.5,"Enabling hub on the existing wheel");
        if hub_ids.is_empty(){let current=inspect()?;let anchors:Vec<Value>=bore_ids.iter().chain(pilot_ids.iter()).cloned().collect();hub_ids=add_annular_hub(name,prefix,base,&current,&mut owned,&rec["folder_id"],&anchors)?;}
        else{call("timeline.suppress",json!({"features":hub_ids,"suppressed":false}))?;}
    }
    if structural&&s.profile!=base {
        control::progress(0.65,"Applying shaft profile on the existing wheel");
        if bore_ids.is_empty(){let current=inspect()?;bore_ids=add_bore_override(name,prefix,base,&current,&mut owned,&rec["folder_id"],&pilot_ids)?;}
        else{call("timeline.suppress",json!({"features":bore_ids,"suppressed":false}))?;}
    }
    if structural&&s.screw {
        control::progress(0.75,"Enabling radial pilot on the existing wheel");
        if pilot_ids.is_empty(){let current=inspect()?;pilot_ids=add_pilot(name,prefix,&current,&mut owned,&rec["folder_id"])?;}
        else{call("timeline.suppress",json!({"features":pilot_ids,"suppressed":false}))?;}
    }
    let after=inspect()?;
    verify_feature_states(&before,&after,&owned,&disabled_with_bore(new_on,&hub_ids,s.screw,&pilot_ids,&s.profile,base,&bore_ids))?;
    verify_option_order(&after,&hub_ids,&bore_ids,&pilot_ids)?;
    if !body_exists(&after,name)||!same_body_names(&before,&after){return Err(invalid("geometry","The rebuilt wheel body is missing or the set of body names has changed."));}
    if structural {
        let (final_later,final_moves,final_motion)=structural_scope(&after,&owned,name)?;
        if final_later!=later||final_moves!=moves||final_motion!=motion{return Err(invalid("timeline","The set or order of later wheel groups or Move definitions changed."));}
        let old_foreign:Vec<Value>=rows(&before)?.iter().filter(|f|!owned.contains(&f["id"])).map(|f|json!([f["id"],f["suppressed"],f["rolled_back"],f["error"]])).collect();
        let new_foreign:Vec<Value>=rows(&after)?.iter().filter(|f|!owned.contains(&f["id"])).map(|f|json!([f["id"],f["suppressed"],f["rolled_back"],f["error"]])).collect();
        if old_foreign!=new_foreign{return Err(invalid("timeline","Unrelated history changed during the structural edit."));}
        let b=closed_measure(name)?;
        let same_ring=(s.r-old.r).abs()<1e-8&&s.n==old.n&&(s.d-old.d).abs()<1e-8&&(s.t-old.t).abs()<1e-8;
        if rotated{
            let local=local_measure(&after,&owned,name)?;
            verify_local_height(&local,s)?;
            verify_unchanged_measure(name,&b)?;
            verify_rigid_measure(&local,&b,&motion)?;
            if same_ring{
                let prior=local_before.as_ref().ok_or_else(||invalid("geometry","Missing original local wheel measurement."))?;
                for k in ["min","max"]{for i in 0..2{
                    if (local["bbox"][k][i].as_f64().unwrap()-prior["bbox"][k][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("geometry","The rebuilt wheel changed its local XY envelope."));}
                }}
            }
            // Rollback/restore must also preserve the validated downstream history.
            let restored=inspect()?;
            if !same_body_names(&after,&restored)||structural_scope(&restored,&owned,name)?!=(later.clone(),moves.clone(),motion.clone()){
                return Err(invalid("timeline","The native Move history changed during placement verification."));
            }
            verify_feature_states(&after,&restored,&owned,&disabled_with_bore(new_on,&hub_ids,s.screw,&pilot_ids,&s.profile,base,&bore_ids))?;
        }else{
            let height=b["bbox"]["max"][2].as_f64().unwrap()-b["bbox"]["min"][2].as_f64().unwrap();
            if (height-s.w-s.hub_h).abs()>0.05{return Err(invalid("geometry","The rebuilt wheel has an unexpected axial height."));}
            if let Some(old_b)=&placed_before{
                if (b["bbox"]["min"][2].as_f64().unwrap()-shift[2]).abs()>0.05{return Err(invalid("geometry","The rebuilt wheel changed its axial placement."));}
                if same_ring{
                    for k in ["min","max"]{for i in 0..2{
                        if (b["bbox"][k][i].as_f64().unwrap()-old_b["bbox"][k][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("geometry","The rebuilt wheel changed its XY placement."));}
                    }}
                }
            }
        }
        for (other,measurement) in &later_measurements{verify_unchanged_measure(other,measurement)?;}
    }
    let mut record=rec;record["feature_ids"]=json!(owned);record["config"]=full_config(v,name);record["report"]=s.report.clone();save_record(name,record)?;
    user_storage::set("last-wheel",&full_config(v,name).to_string())?;
    control::progress(1.0,"Wheel updated");Ok(name.clone())
}
// Hidden, scratch-design regression entry. Unlike prior negative-only edit tests,
// this exercises generate -> update -> remove/add -> measure on the actual host.
fn measure_height(name:&str,expected:f64,diameter:f64)->Result<f64,PluginError>{
    let m=reply("inspect.measure",json!({"bodies":[name]}))?;
    let b=m["bodies"].as_array().and_then(|a|a.first()).ok_or_else(||invalid("regression","Host measurement did not return the wheel."))?;
    if b["closed"]!=true {return Err(invalid("regression","The measured wheel is not a closed solid."));}
    let min=b["bbox"]["min"][2].as_f64().ok_or_else(||invalid("regression","Missing minimum Z in the wheel bounding box."))?;
    let max=b["bbox"]["max"][2].as_f64().ok_or_else(||invalid("regression","Missing maximum Z in the wheel bounding box."))?;
    if ((max-min)-expected).abs()>0.05{return Err(invalid("regression",format!("Expected axial height {:.2} mm, measured {:.2} mm",expected,max-min)));}
    for axis in 0..2 {
        let lo=b["bbox"]["min"][axis].as_f64().ok_or_else(||invalid("regression","Missing minimum XY coordinate in the wheel bounding box."))?;
        let hi=b["bbox"]["max"][axis].as_f64().ok_or_else(||invalid("regression","Missing maximum XY coordinate in the wheel bounding box."))?;
        if ((hi-lo)-diameter).abs()>0.1{return Err(invalid("regression",format!("Expected wheel diameter {:.2} mm, measured {:.2} mm",diameter,hi-lo)));}
    }
    Ok(max-min)
}
fn regression_edit(v:&Value)->Result<Value,PluginError>{
    let doc=inspect()?;
    if !rows(&doc)?.is_empty()||!doc["bodies"].as_array().is_some_and(|a|a.is_empty()) {return Err(invalid("regression","Run the regression only in an empty scratch design."));}
    let start_on=v["start_with_hub"].as_bool().unwrap_or(false);
    let mut cfg=json!({"body_name":"BCL-Regression","target_pitch_diameter":35.0,"hub_h":if start_on{8.0}else{0.0}});
    let initial=calculate(&cfg)?;
    let (name,_)=generate(&initial,&cfg)?;cfg["body_name"]=json!(name);
    let h0=measure_height(&name,if start_on{16.0}else{8.0},2.0*initial.r)?;
    cfg["target_pitch_diameter"]=json!(45.0);
    let resized=calculate(&cfg)?;update(&resized,&cfg)?;
    let original_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing original feature identities."))?;
    let _=measure_height(&name,if start_on{16.0}else{8.0},2.0*resized.r)?;
    cfg["hub_h"]=json!(if start_on{0.0}else{8.0});let toggled=calculate(&cfg)?;update(&toggled,&cfg)?;
    let h1=measure_height(&name,if start_on{8.0}else{16.0},2.0*toggled.r)?;
    cfg["hub_h"]=json!(if start_on{8.0}else{0.0});let restored=calculate(&cfg)?;update(&restored,&cfg)?;
    let h2=measure_height(&name,if start_on{16.0}else{8.0},2.0*restored.r)?;
    cfg["hub_h"]=json!(6.0);let final_spec=calculate(&cfg)?;update(&final_spec,&cfg)?;
    let h3=measure_height(&name,14.0,2.0*final_spec.r)?;
    let record=stored(&name)?;
    let final_ids=record["feature_ids"].as_array().ok_or_else(||invalid("regression","Missing final feature identities."))?;
    if !original_ids.iter().all(|id|final_ids.contains(id)) || record["config"]["hub_h"].as_f64()!=Some(6.0) {return Err(invalid("regression","The original feature identities or saved settings were lost."));}
    Ok(json!({"passed":true,"body":name,"pockets":final_spec.n,"initial_height":h0,"toggled_height":h1,"restored_height":h2,"final_height":h3}))
}
fn measure_volume(name:&str)->Result<f64,PluginError>{
    let m=reply("inspect.measure",json!({"bodies":[name]}))?;
    let b=m["bodies"].as_array().and_then(|a|a.first()).ok_or_else(||invalid("regression","Host measurement did not return the wheel."))?;
    if b["closed"]!=true{return Err(invalid("regression","Wheel is not a closed solid."));}
    b["volume_mm3"].as_f64().filter(|x|x.is_finite()&&*x>0.0).ok_or_else(||invalid("regression","Missing or invalid measured volume."))
}
fn regression_pilot(v:&Value)->Result<Value,PluginError>{
    let doc=inspect()?;
    if !rows(&doc)?.is_empty()||!doc["bodies"].as_array().is_some_and(|a|a.is_empty()) {return Err(invalid("regression","Run the regression only in an empty scratch design."));}
    let start_on=v["start_with_pilot"].as_bool().unwrap_or(false);
    let dflat=v["d_flat"].as_bool().unwrap_or(false);
    let add_hub=v["add_hub_first"].as_bool().unwrap_or(false);
    if add_hub&&(dflat||start_on){return Err(invalid("regression","The appended-hub fixture requires a round bore and pilot initially off."));}
    let mut cfg=json!({"body_name":"BCL-Pilot-Regression","target_pitch_diameter":35.0,"hub_h":if add_hub{0.0}else{8.0},"hub_d":16.0,"screw":start_on,"shaft_profile":if dflat{"d-flat"}else{"round"},"flat_span":4.5,"screw_d":2.5});
    let spec=calculate(&cfg)?;let (name,_)=generate(&spec,&cfg)?;cfg["body_name"]=json!(name);
    if add_hub{cfg["hub_h"]=json!(8.0);update(&calculate(&cfg)?,&cfg)?;}
    let initial=measure_volume(&name)?;
    let first=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing initial feature identities."))?;
    cfg["screw"]=json!(!start_on);update(&calculate(&cfg)?,&cfg)?;
    let toggled=measure_volume(&name)?;
    let removed=if start_on{toggled-initial}else{initial-toggled};
    // A real 2.5 mm pilot through the hub wall removes roughly 25 mm³.
    // Allow integration error on curved faces, but reject a no-op or a gross cut.
    if removed<8.0||removed>55.0{return Err(invalid("regression",format!("Unexpected radial pilot volume difference: {:.3} mm³",removed)));}
    let active_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing pilot feature identities."))?;
    cfg["screw"]=json!(start_on);update(&calculate(&cfg)?,&cfg)?;
    let restored=measure_volume(&name)?;
    if (initial-restored).abs()>1.0{return Err(invalid("regression","Pilot toggle did not restore the original volume."));}
    cfg["screw"]=json!(true);update(&calculate(&cfg)?,&cfg)?;
    let enabled=measure_volume(&name)?;
    let record=stored(&name)?;
    let final_ids=record["feature_ids"].as_array().ok_or_else(||invalid("regression","Missing final feature identities."))?;
    if !first.iter().all(|id|final_ids.contains(id))||final_ids.as_slice()!=active_ids.as_slice()||record["config"]["screw"]!=true {return Err(invalid("regression","Feature identities or saved pilot settings were lost."));}
    if (enabled-(if start_on{initial}else{toggled})).abs()>1.0{return Err(invalid("regression","Re-enabled pilot volume differs from the original pilot volume."));}
    let _=measure_height(&name,16.0,2.0*spec.r)?;
    Ok(json!({"passed":true,"body":name,"removed_volume_mm3":removed,"d_flat":dflat}))
}
fn regression_bore(v:&Value)->Result<Value,PluginError>{
    let doc=inspect()?;
    if !rows(&doc)?.is_empty()||!doc["bodies"].as_array().is_some_and(|a|a.is_empty()){return Err(invalid("regression","Run the regression only in an empty scratch design."));}
    let start_d=v["start_d_flat"].as_bool().unwrap_or(false);
    let hub=v["hub"].as_bool().unwrap_or(false);
    let appended=v["appended_hub"].as_bool().unwrap_or(false);
    let pilot=v["pilot"].as_bool().unwrap_or(false);
    if (appended&&(!hub||start_d||pilot))||(pilot&&!hub){return Err(invalid("regression","Invalid bore regression fixture."));}
    let original=if start_d{"d-flat"}else{"round"};let alternate=if start_d{"round"}else{"d-flat"};
    let mut cfg=json!({"body_name":"BCL-Bore-Regression","shaft_profile":original,"flat_span":3.5,"shaft":5.0,"hub_h":if hub&&!appended{8.0}else{0.0},"hub_d":16.0,"screw":pilot,"screw_d":2.5});
    let (name,_)=generate(&calculate(&cfg)?,&cfg)?;cfg["body_name"]=json!(name);
    if appended{cfg["hub_h"]=json!(8.0);update(&calculate(&cfg)?,&cfg)?;}
    // A recorded pilot can be present even when suppressed. Insert the bore
    // correction before it, and verify a re-enabled pilot still removes material.
    if pilot{cfg["screw"]=json!(false);update(&calculate(&cfg)?,&cfg)?;}
    let initial=measure_volume(&name)?;
    let old_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing original feature identities."))?;
    cfg["shaft_profile"]=json!(alternate);update(&calculate(&cfg)?,&cfg)?;
    let changed=measure_volume(&name)?;
    let radius=2.5_f64;let x=1.0_f64;let expected=(radius*radius*(x/radius).acos()-x*(radius*radius-x*x).sqrt())*if hub{16.0}else{8.0};
    let delta=if start_d{initial-changed}else{changed-initial};
    if (delta-expected).abs()>1.5_f64.max(expected*0.08){return Err(invalid("regression",format!("Incorrect bore correction volume: measured {delta:.3}, expected {expected:.3} mm³.")));}
    let active_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing correction feature identities."))?;
    cfg["shaft_profile"]=json!(original);update(&calculate(&cfg)?,&cfg)?;
    if (measure_volume(&name)?-initial).abs()>1.0{return Err(invalid("regression","Original bore volume was not restored."));}
    cfg["shaft_profile"]=json!(alternate);update(&calculate(&cfg)?,&cfg)?;
    if (measure_volume(&name)?-changed).abs()>1.0{return Err(invalid("regression","Re-enabled bore volume differs from the first conversion."));}
    if pilot{cfg["screw"]=json!(true);update(&calculate(&cfg)?,&cfg)?;let with_pilot=measure_volume(&name)?;if changed-with_pilot<8.0{return Err(invalid("regression","The pilot did not remove material after the bore conversion."));}}
    let record=stored(&name)?;let final_ids=record["feature_ids"].as_array().ok_or_else(||invalid("regression","Missing final feature identities."))?;
    if !old_ids.iter().all(|id|final_ids.contains(id))||final_ids.as_slice()!=active_ids.as_slice()||record["config"]["shaft_profile"]!=alternate{return Err(invalid("regression","Original feature identities or saved bore settings were lost."));}
    let _=measure_height(&name,if hub{16.0}else{8.0},2.0*calculate(&cfg)?.r)?;
    Ok(json!({"passed":true,"body":name,"start_d_flat":start_d,"hub":hub,"appended_hub":appended,"pilot":pilot,"volume_delta_mm3":delta,"expected_delta_mm3":expected}))
}
fn regression_combined(v:&Value)->Result<Value,PluginError>{
    let doc=inspect()?;
    if !rows(&doc)?.is_empty()||!doc["bodies"].as_array().is_some_and(|a|a.is_empty()){return Err(invalid("regression","Run the regression only in an empty scratch design."));}
    let start_d=v["start_d_flat"].as_bool().unwrap_or(false);
    let start_hub=v["start_with_hub"].as_bool().unwrap_or(false);
    let prior_override=v["prior_override"].as_bool().unwrap_or(false);
    let earlier=v["earlier_wheel"].as_bool().unwrap_or(false);
    let native=if start_d{"d-flat"}else{"round"};let alternate=if start_d{"round"}else{"d-flat"};
    let mut cfg=json!({"body_name":"BCL-Combined","shaft_profile":native,"flat_span":3.5,"shaft":5.0,"hub_h":if start_hub{8.0}else{0.0},"hub_d":16.0,"screw":start_hub,"screw_d":2.5});
    let (name,_)=generate(&calculate(&cfg)?,&cfg)?;cfg["body_name"]=json!(name);
    // Exercise inserting a hub before an already recorded bore correction.
    if prior_override{cfg["shaft_profile"]=json!(alternate);update(&calculate(&cfg)?,&cfg)?;cfg["shaft_profile"]=json!(native);update(&calculate(&cfg)?,&cfg)?;}
    let initial=cfg.clone();let initial_measure=closed_measure(&name)?;
    let original_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing original IDs."))?;
    let mut final_cfg=initial.clone();final_cfg["shaft_profile"]=json!(alternate);final_cfg["hub_h"]=json!(if start_hub{0.0}else{8.0});final_cfg["screw"]=json!(!start_hub);
    let mut reference=final_cfg.clone();reference["body_name"]=json!("BCL-Fresh-Reference");
    let ref_before=if earlier{Some(generate(&calculate(&reference)?,&reference)?.0)}else{None};
    update(&calculate(&final_cfg)?,&final_cfg)?;
    let edited=closed_measure(&name)?;
    let edited_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing edited IDs."))?;
    let ref_name=match ref_before{Some(name)=>name,None=>generate(&calculate(&reference)?,&reference)?.0};
    let expected=closed_measure(&ref_name)?;
    let actual_v=edited["volume_mm3"].as_f64().unwrap();let expected_v=expected["volume_mm3"].as_f64().unwrap();
    if (actual_v-expected_v).abs()>1.5_f64.max(expected_v*0.0005){return Err(invalid("regression",format!("Combined edited volume {actual_v:.3} does not match fresh geometry {expected_v:.3}.")));}
    for key in ["min","max"]{for i in 0..3{if (edited["bbox"][key][i].as_f64().unwrap()-expected["bbox"][key][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("regression","Combined edited bounds differ from the fresh reference."));}}}
    // With the reference now following the edited wheel, exercise roundtrip
    // without recreating either body, including restoration of dormant options.
    update(&calculate(&initial)?,&initial)?;
    if (measure_volume(&name)?-initial_measure["volume_mm3"].as_f64().unwrap()).abs()>1.0{return Err(invalid("regression","Combined roundtrip did not restore original volume."));}
    update(&calculate(&final_cfg)?,&final_cfg)?;
    if (measure_volume(&name)?-actual_v).abs()>1.0{return Err(invalid("regression","Combined reactivation did not restore edited volume."));}
    verify_unchanged_measure(&ref_name,&expected)?;
    let rec=stored(&name)?;let ids=rec["feature_ids"].as_array().ok_or_else(||invalid("regression","Missing final feature IDs."))?;
    if !original_ids.iter().all(|id|ids.contains(id))||ids!=&edited_ids||rec["config"]["shaft_profile"]!=alternate||rec["config"]["screw"]!=json!(!start_hub)||rec["config"]["hub_h"]!=final_cfg["hub_h"]{return Err(invalid("regression","Combined edit lost feature IDs or saved values."));}
    Ok(json!({"passed":true,"start_d_flat":start_d,"start_with_hub":start_hub,"prior_override":prior_override,"earlier_wheel":earlier,"edited_volume_mm3":actual_v,"fresh_volume_mm3":expected_v}))
}
// Specifically validate the new D-shaped annular hub, without a round
// override masking an incorrectly round hub. Compare to a native D wheel.
fn regression_d_hub()->Result<Value,PluginError>{
    let doc=inspect()?;if !rows(&doc)?.is_empty(){return Err(invalid("regression","Run in an empty scratch design."));}
    let mut cfg=json!({"body_name":"BCL-D-Hub","shaft_profile":"d-flat","flat_span":3.5,"shaft":5.0,"hub_h":0.0,"hub_d":16.0});
    let (name,_)=generate(&calculate(&cfg)?,&cfg)?;cfg["body_name"]=json!(name);
    let first=closed_measure(&name)?;cfg["hub_h"]=json!(8.0);cfg["screw"]=json!(true);update(&calculate(&cfg)?,&cfg)?;
    let mut reference=cfg.clone();reference["body_name"]=json!("BCL-D-Hub-Reference");let (ref_name,_)=generate(&calculate(&reference)?,&reference)?;
    let edited=measure_volume(&name)?;let fresh=measure_volume(&ref_name)?;if (edited-fresh).abs()>1.5_f64.max(fresh*0.0005){return Err(invalid("regression","D-shaped appended hub does not match native D geometry."));}
    cfg["screw"]=json!(false);cfg["hub_h"]=json!(0.0);update(&calculate(&cfg)?,&cfg)?;if (measure_volume(&name)?-first["volume_mm3"].as_f64().unwrap()).abs()>1.0{return Err(invalid("regression","Removing the D hub did not restore original volume."));}
    Ok(json!({"passed":true,"edited_volume_mm3":edited,"fresh_volume_mm3":fresh}))
}
fn regression_foreign()->Result<Value,PluginError>{
    let doc=inspect()?;if !rows(&doc)?.is_empty(){return Err(invalid("regression","Run in an empty scratch design."));}
    let mut cfg=json!({"body_name":"BCL-Guard","hub_h":0.0});let (name,_)=generate(&calculate(&cfg)?,&cfg)?;cfg["body_name"]=json!(name);
    call("solid.cylinder",json!({"diameter":5,"height":5,"base":[60,0,0],"operation":"new","body_name":"Foreign","name":"Foreign feature"}))?;
    let before=inspect()?;let body=closed_measure(&name)?;let old_record=stored(&name)?;
    cfg["hub_h"]=json!(8.0);
    if update(&calculate(&cfg)?,&cfg).is_ok(){return Err(invalid("regression","Unmanaged history was incorrectly accepted."));}
    let after=inspect()?;if feature_ids(&before)?!=feature_ids(&after)?||!same_body_names(&before,&after)||stored(&name)?!=old_record{return Err(invalid("regression","Rejected structural edit changed the design."));}
    verify_unchanged_measure(&name,&body)?;Ok(json!({"passed":true}))
}
fn regression_positioned(v:&Value)->Result<Value,PluginError>{
    let doc=inspect()?;if !rows(&doc)?.is_empty(){return Err(invalid("regression","Run in an empty scratch design."));}
    let mode=string(v,"mode","translate")?;
    let mut cfg=json!({"body_name":"BCL-Positioned","shaft_profile":"round","shaft":5.0,"flat_span":3.5,"hub_h":0.0,"hub_d":16.0,"screw":false,"screw_d":2.5});
    let (name,_)=generate(&calculate(&cfg)?,&cfg)?;cfg["body_name"]=json!(name);
    let initial=cfg.clone();
    if mode=="copy"||mode=="expression"{
        let params=if mode=="expression"{json!({"bodies":[name],"translate":["10 mm + 1 mm","0 mm","0 mm"]})}
            else{json!({"bodies":[name],"translate":["60 mm","0 mm","0 mm"],"copy":true,"body_name":"BCL-Copy"})};
        call("solid.move",params)?;
        let before=inspect()?;let record=stored(&name)?;let measure=closed_measure(&name)?;
        cfg["hub_h"]=json!(8.0);
        if update(&calculate(&cfg)?,&cfg).is_ok(){return Err(invalid("regression","Unsupported Move was accepted."));}
        let after=inspect()?;
        if feature_ids(&before)?!=feature_ids(&after)?||!same_body_names(&before,&after)||stored(&name)?!=record{return Err(invalid("regression","Rejected Move edit changed the design."));}
        verify_unchanged_measure(&name,&measure)?;
        return Ok(json!({"passed":true,"mode":mode}));
    }
    if ["rotate","rotate-z","mixed","mixed-cycle"].contains(&mode){
        // Compare an edited positioned wheel to a separately generated
        // wheel with identical final parameters and native Move sequence.
        fn pose(name:&str,mode:&str)->Result<(),PluginError>{
            if mode=="rotate"{
                call("solid.move",json!({"bodies":[name],"axis":[1,0,0],"angle":"30 deg"}))?;
            }else if mode=="rotate-z"{
                call("solid.move",json!({"bodies":[name],"axis":[0,0,1],"origin":["3 mm","-6 mm","0 mm"],"angle":"47 deg"}))?;
            }else{
                call("solid.move",json!({"bodies":[name],"translate":["0 mm","61 mm","5 mm"]}))?;
                call("solid.move",json!({"bodies":[name],"axis":[0.6,0,0.8],"origin":["2 mm","12 mm","4 mm"],"angle":"138.5904 deg","translate":["3 mm","-2 mm","7 mm"]}))?;
                call("solid.move",json!({"bodies":[name],"axis":[0,1,0],"angle":"-37 deg"}))?;
            }
            Ok(())
        }
        pose(&name,mode)?;
        let original=closed_measure(&name)?;
        let old_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing original IDs."))?;
        cfg["hub_h"]=json!(8.0);cfg["shaft_profile"]=json!("d-flat");cfg["screw"]=json!(true);
        // Keep the host-call budget at the stock 256. Exercise the full
        // repeated mixed-motion cycle separately from the fresh-reference
        // comparison, just as each GUI Apply is a separate transaction.
        if mode=="mixed-cycle"{
            update(&calculate(&cfg)?,&cfg)?;
            let edited=closed_measure(&name)?;
            let ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing edited IDs."))?;
            if !old_ids.iter().all(|id|ids.contains(id)){return Err(invalid("regression","Original wheel features were lost."));}
            update(&calculate(&initial)?,&initial)?;
            verify_unchanged_measure(&name,&original)?;
            update(&calculate(&cfg)?,&cfg)?;
            verify_unchanged_measure(&name,&edited)?;
            if stored(&name)?["feature_ids"]!=json!(ids){return Err(invalid("regression","Repeated edits changed feature identities."));}
            return Ok(json!({"passed":true,"mode":mode}));
        }
        let mut reference=cfg.clone();reference["body_name"]=json!("BCL-Rotated-Reference");
        let (other,_)=generate(&calculate(&reference)?,&reference)?;
        pose(&other,mode)?;
        let expected=closed_measure(&other)?;let other_record=stored(&other)?;
        update(&calculate(&cfg)?,&cfg)?;
        let edited=closed_measure(&name)?;
        let vol=expected["volume_mm3"].as_f64().unwrap();
        if (edited["volume_mm3"].as_f64().unwrap()-vol).abs()>1.5_f64.max(vol*0.0005){return Err(invalid("regression","Edited rotated wheel does not match fresh geometry."));}
        for k in ["min","max"]{for i in 0..3{
            if (edited["bbox"][k][i].as_f64().unwrap()-expected["bbox"][k][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("regression","Edited rotated wheel bounds differ from the fresh positioned reference."));}
        }}
        let cm=measurement_point(&edited["center_of_mass"])?;let ref_cm=measurement_point(&expected["center_of_mass"])?;
        if (0..3).any(|i|(cm[i]-ref_cm[i]).abs()>0.05){return Err(invalid("regression","Edited rotated wheel lost centre placement."));}
        let ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing edited IDs."))?;
        if !old_ids.iter().all(|id|ids.contains(id)){return Err(invalid("regression","Original wheel features were lost."));}
        if mode!="mixed"{
            update(&calculate(&initial)?,&initial)?;
            verify_unchanged_measure(&name,&original)?;
            update(&calculate(&cfg)?,&cfg)?;
            verify_unchanged_measure(&name,&edited)?;
        }
        verify_unchanged_measure(&other,&expected)?;
        if stored(&other)?!=other_record{return Err(invalid("regression","Independent wheel record changed."));}
        return Ok(json!({"passed":true,"mode":mode}));
    }
    if mode=="independent"{
        // Reproduce the GUI document: both wheel groups precede the Moves.
        // First edit the newer wheel after an earlier wheel's translation.
        let mut other_cfg=cfg.clone();other_cfg["body_name"]=json!("BCL-Independent");
        let (other,_)=generate(&calculate(&other_cfg)?,&other_cfg)?;other_cfg["body_name"]=json!(other);
        call("solid.move",json!({"bodies":[name],"translate":["0 mm","61 mm","0 mm"],"name":"Move1"}))?;
        let initial_a=closed_measure(&name)?;
        other_cfg["hub_h"]=json!(8.0);
        update(&calculate(&other_cfg)?,&other_cfg)?;
        verify_unchanged_measure(&name,&initial_a)?;
        // Now the other wheel is rotated around a fixed arbitrary axis and
        // origin, matching the reported GUI case. Its rotation must not
        // prevent the first wheel's structural edit.
        call("solid.move",json!({"bodies":[other],"axis":[-0.3779644730092272,-0.15655801081562157,-0.9124869568340761],"origin":["0 mm","0 mm","4 mm"],"angle":"138.5904 deg","name":"Move2"}))?;
        let rotated=closed_measure(&other)?;let other_record=stored(&other)?;
        cfg["hub_h"]=json!(8.0);cfg["shaft_profile"]=json!("d-flat");cfg["screw"]=json!(true);
        update(&calculate(&cfg)?,&cfg)?;
        let edited=closed_measure(&name)?;
        if (edited["bbox"]["max"][2].as_f64().unwrap()-16.0).abs()>0.05{return Err(invalid("regression","Translated wheel lost hub height."));}
        for k in ["min","max"]{for i in 0..2{
            if (edited["bbox"][k][i].as_f64().unwrap()-initial_a["bbox"][k][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("regression","Translated wheel lost XY placement."));}
        }}
        verify_unchanged_measure(&other,&rotated)?;
        if stored(&other)?!=other_record{return Err(invalid("regression","Independent wheel record changed."));}
        update(&calculate(&initial)?,&initial)?;
        verify_unchanged_measure(&name,&initial_a)?;
        verify_unchanged_measure(&other,&rotated)?;
        update(&calculate(&cfg)?,&cfg)?;
        verify_unchanged_measure(&name,&edited)?;
        verify_unchanged_measure(&other,&rotated)?;
        return Ok(json!({"passed":true,"mode":mode}));
    }
    if mode!="translate"&&mode!="successive"{return Err(invalid("regression","Unknown positioning mode."));}
    call("solid.move",json!({"bodies":[name],"translate":["60 mm","12 mm","5 mm"],"name":"Position first wheel"}))?;
    cfg["hub_h"]=json!(8.0);cfg["shaft_profile"]=json!("d-flat");cfg["screw"]=json!(true);
    let mut reference=cfg.clone();reference["body_name"]=json!("BCL-Positioned-Reference");
    let (other,_)=generate(&calculate(&reference)?,&reference)?;
    call("solid.move",json!({"bodies":[other],"translate":["-60 mm","20 mm","-3 mm"],"name":"Position second wheel"}))?;
    if mode=="successive"{call("solid.move",json!({"bodies":[name],"translate":["10 mm","-2 mm","4 mm"],"name":"Move first again"}))?;}
    let placed=closed_measure(&name)?;let expected=closed_measure(&other)?;
    let old_ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing original IDs."))?;
    update(&calculate(&cfg)?,&cfg)?;
    let b=closed_measure(&name)?;
    let volume=b["volume_mm3"].as_f64().unwrap();let ref_volume=expected["volume_mm3"].as_f64().unwrap();
    if (volume-ref_volume).abs()>1.5_f64.max(ref_volume*0.0005){return Err(invalid("regression","Moved wheel does not match fresh geometry."));}
    for k in ["min","max"]{for i in 0..2{
        if (b["bbox"][k][i].as_f64().unwrap()-placed["bbox"][k][i].as_f64().unwrap()).abs()>0.05{return Err(invalid("regression","Edited wheel lost XY placement."));}
    }}
    let z=if mode=="successive"{9.0}else{5.0};
    if (b["bbox"]["min"][2].as_f64().unwrap()-z).abs()>0.05||(b["bbox"]["max"][2].as_f64().unwrap()-z-16.0).abs()>0.05{return Err(invalid("regression","Edited wheel lost Z placement or hub height."));}
    let ids=stored(&name)?["feature_ids"].as_array().cloned().ok_or_else(||invalid("regression","Missing edited IDs."))?;
    if !old_ids.iter().all(|id|ids.contains(id)){return Err(invalid("regression","Original wheel features were lost."));}
    update(&calculate(&initial)?,&initial)?;
    verify_unchanged_measure(&name,&placed)?;
    update(&calculate(&cfg)?,&cfg)?;
    verify_unchanged_measure(&name,&b)?;
    verify_unchanged_measure(&other,&expected)?;
    Ok(json!({"passed":true,"mode":mode}))
}
// Reproduce one physically validated specimen; not a new sizing law.
impl Guest for Plugin {
    fn execute(entry:String,params:String)->Result<String,PluginError>{
        let mut p:Value=serde_json::from_str(&params).map_err(|e|invalid("params",e))?;
        if entry=="help" {return Ok("null".into());}
        if entry=="regression-edit" {return Ok(regression_edit(&p)?.to_string());}
        if entry=="regression-pilot" {return Ok(regression_pilot(&p)?.to_string());}
        if entry=="regression-bore" {return Ok(regression_bore(&p)?.to_string());}
        if entry=="regression-combined" {return Ok(regression_combined(&p)?.to_string());}
        if entry=="regression-d-hub" {return Ok(regression_d_hub()?.to_string());}
        if entry=="regression-foreign" {return Ok(regression_foreign()?.to_string());}
        if entry=="regression-positioned" {return Ok(regression_positioned(&p)?.to_string());}
        if entry=="last-settings" {
            let config=user_storage::get("last-wheel")?.ok_or_else(||invalid("settings","Generate a wheel first to save your last settings."))?;
            let mut config:Value=serde_json::from_str(&config).map_err(|e|invalid("settings",e))?;
            if let Some(fields)=config.as_object_mut(){fields.remove("advanced");}
            forms::open("generate",&config.to_string())?;return Ok("null".into());
        }
        if entry=="edit-wheel" {
            let name=p["bodies"].as_array().and_then(|xs|xs.first()).and_then(Value::as_str).ok_or_else(||invalid("bodies","Select one generated wheel."))?;
            let rec=stored(name)?;if !body_exists(&inspect()?,name){return Err(invalid("bodies","The saved body no longer exists."));}
            let mut config=rec["config"].clone();
            if let Some(fields)=config.as_object_mut(){fields.remove("advanced");}
            config["edit_action"]=json!("update");
            forms::open("update-wheel",&config.to_string())?;return Ok("null".into());
        }
        if entry=="update-wheel" {
            // Some conditional fields are not submitted. Start with the selected
            // wheel's saved inputs, then overlay the fields the host actually sent.
            let name=string(&p,"body_name","")?.to_string();
            if name.trim().is_empty(){return Err(invalid("body_name","The selected wheel identity is missing. Reopen Edit Wheel."));}
            let rec=stored(&name)?;
            let mut merged=rec["config"].as_object().cloned().ok_or_else(||invalid("body_name","Saved wheel inputs are missing."))?;
            let submitted=p.as_object().ok_or_else(||invalid("params","Expected an object."))?;
            for (key,value) in submitted {merged.insert(key.clone(),value.clone());}
            p=Value::Object(merged);
        }
        let mut s=calculate(&p)?;
        match entry.as_str(){"calculate"=>{},"generate"=>{let (actual,count)=generate(&s,&p)?;s.report["body"]=json!(actual);s.report["timeline_feature_count"]=json!(count);s.report["timeline_group_verified"]=json!(true);},"update-wheel"=>{let action=edit_action(&p)?;let actual=update(&s,&p)?;s.report["body"]=json!(actual);s.report["edit_action"]=json!(action);if action=="variant"{s.report["original_preserved"]=json!(true);}},_=>return Err(invalid("entry","Unknown entry"))}
        Ok(s.report.to_string())
    }
}
fn summarize(s:&Spec,show_target:bool)->String {
    let r=&s.report;
    let mut msg=format!("{} pockets · Wheel Ø {:.2} mm · Envelope Ø {:.2} mm",s.n,2.0*s.r,r["guide_envelope_diameter"].as_f64().unwrap_or(0.0));
    if show_target && r["target_possible"]==true {if let Some(delta)=r["target_delta"].as_f64(){msg.push_str(&format!(" · Δ {:+.2} mm",delta));}}
    msg.push_str(&format!(" · {}.",r["verdict"].as_str().unwrap_or("Review")));
    for key in ["errors","warnings"] {if let Some(items)=r[key].as_array(){for item in items {if let Some(t)=item.as_str(){if msg.len()+t.len()<880 {msg.push(' ');msg.push_str(t);}}}}}
    msg
}
fn help_text(topic:&str)->&'static str { match topic {
 "guide"=>"Full-size, zoomable diagrams: download User-Guide.html from https://github.com/pozek/ball-chain-lab/releases or extract it from the installable plugin ZIP. Open the file in your browser. The repository and new release must be accessible to your account.",
 "chain-3.2-4"=>"Spherical beads: 3.2 mm diameter, 4 mm pitch, nominal cord 1 mm. Verify with a caliper. The small pitch allows compact wheels, but the bridges are narrow.",
 "chain-3.8-9"=>"Spherical beads: 3.8 mm diameter, 9 mm pitch, nominal cord 1.2 mm. Verify actual dimensions.",
 "chain-4.5-6"=>"Spherical beads: 4.5 mm diameter, 6 mm pitch, nominal cord 1.8 mm. This is the default preset.",
 "chain-4.5-6.2"=>"Spherical beads: 4.5 mm diameter, 6.2 mm pitch, nominal cord 1.8 mm. The small difference from 6 mm pitch matters over a full revolution.",
 "chain-4.5-12"=>"Spherical beads: 4.5 mm diameter, 12 mm pitch, nominal cord 1.8 mm. Longer pitch means a larger wheel for the same pocket count.",
 "chain-oval-6.2-4.5-12"=>"Oval bead: 6.2 mm along the chain, 4.5 mm across, 12 mm pitch. Nominal cord 1.8 mm. Approximate sizing only; no CAD generation.",
 "chain-oval-6.5-5.8-13.5"=>"Oval bead: 6.5 mm along the chain, 5.8 mm across, 13.5 mm pitch. Nominal cord 2 mm. Approximate sizing only; no CAD generation.",
 "measure"=>"Measure the bead width across the chain, bead length along the chain, and cord diameter. Measure across 11 beads (10 pitch intervals) and divide the centre-to-centre distance by 10. For equal spherical beads, outside-to-outside distance minus one bead diameter gives the centre distance.",
 "diameters"=>"Wheel outside diameter is the blank diameter. For textile chains, the nominal arc pitch diameter and pocket center diameter are distinct from the blank diameter. The chain and guide envelope includes the beads, radial clearance and guide reserve. Use Maximum envelope when space is restricted. The guide itself is not generated.",
 "clearance"=>"Radial bead clearance is added on both sides: pocket diameter = bead diameter + 2 × clearance. Bore allowance is diametral and is added once to the shaft diameter. Test printed tolerances on your printer.",
 "groove"=>"The open cord channel is calculated from chain pitch, cord diameter and clearance. Standard chains use chord-based clearance; textile chains use a groove equal to cord diameter in width and depth. Wheel thickness must exceed pocket diameter; the groove must not reach the bore.",
 "hub"=>"Shaft diameter plus bore allowance defines the bore. Set hub extension to zero to omit it. The hub must surround the bore and stay inside the pocket ring. D-flat bore uses the measured across-flat span. The optional radial set-screw pilot is unthreaded and requires a tall hub.",
 "editing"=>"Select one wheel created by version 0.3 or later and choose Edit Wheel. Its saved inputs reopen; Update Wheel changes native parameters without deleting the body. Hub, shaft profile and radial pilot can be changed together. Structural edits require an uninterrupted wheel group; later independently recorded Ball Chain Lab wheels are checked for unchanged bounds and volume. Fixed single-wheel translations and fixed-axis rotations, including successive transforms, are supported experimentally. Copies, referenced or expression-driven moves and other unmanaged features still require Create separate variant. Undo and Redo affect the document, not last-used settings.",
 "motor"=>"Chain advance per revolution = pocket count × pitch. Divide by full steps per revolution and microsteps per step for nominal travel per pulse. Actual positioning depends on motor, load and missed steps.",
 "troubleshooting"=>"If no wheel fits, check the selected diameter reference, bead pitch, wheel thickness and shaft. Choose Automatic again after changing the size constraints. For a D-flat shaft, enter an across-flat span greater than half the shaft diameter and smaller than the full diameter. A radial pilot needs a positive hub height. If Edit Wheel refuses the history, keep the original and use Create separate variant only when a new independent wheel is wanted.",
 "positioning"=>"Fixed single-wheel XYZ translations and fixed-axis rotations, including successive moves, are supported for recorded wheels. Edit Wheel keeps the native Move features. Copies, geometry-referenced and expression-driven moves remain restricted for structural edits. Use a disposable document for experiments and verify position after Apply.",
 "limits"=>"Only spherical bead pockets are generated. Oval presets are for approximate sizing. The plugin checks geometry, not torque, strength or safety. Test engagement and retention with a real chain. Keep blind cords away from children.",
 _=>"Select your chain, choose a maximum diameter and enter the shaft size. Read the live recommendation and select an alternative under Wheel option, then enable Preview to inspect the solid. Generate Wheel commits the model. Select a topic for a short explanation. Choose Full user guide for download and offline access instructions."
}}
impl DialogGuest for Plugin {
    fn update_fields(entry:String,values:String)->Result<String,PluginError>{
        let v:Value=serde_json::from_str(&values).map_err(|e|invalid("params",e))?;
        if entry=="help" {return Ok(json!({"topic":{"hint":help_text(v["topic"].as_str().unwrap_or("start"))}}).to_string());}
        if entry!="generate" && entry!="update-wheel" {return Ok("{}".into());}
        let key=if v["mode"].as_str()==Some("n"){"n"}else{"target_pitch_diameter"};
        let mut patches=serde_json::Map::new();
        let calculated=calculate(&v);
        if key!="n" {
            let mut choices=vec![json!({"const":"auto","title":"Automatic — best fit"})];
            // Reuse the live sizing calculation whenever it succeeded; only
            // retry with Automatic when an explicit choice became invalid.
            let fallback=if calculated.is_err()&&v["candidate"].as_str().is_some_and(|c|c!="auto"){
                let mut automatic=v.clone();automatic["candidate"]=json!("auto");calculate(&automatic).ok()
            }else{None};
            if let Some(a)=calculated.as_ref().ok().or(fallback.as_ref()){if let Some(list)=a.report["allowed_options"].as_array(){for option in list{if let Some(n)=option["pockets"].as_u64(){choices.push(json!({"const":n.to_string(),"title":format!("{} pockets · Ø {:.2} mm",n,option["diameter"].as_f64().unwrap_or(0.0))}));}}}}
            patches.insert("candidate".into(),json!({"choices":choices,"default":"auto"}));
        }
        match calculated {
            Ok(s)=>{
                if entry=="update-wheel" {
                    let mut edit_hint=if v["edit_action"].as_str()==Some("variant") {
                        "A new wheel will be generated. The original stays unchanged.".to_string()
                    } else {"Update this wheel in place, keeping its identity.".to_string()};
                    if v["edit_action"].as_str()!=Some("variant") {
                        if let Ok(rec)=stored(&s.name) {if let Ok(old)=calculate_model(&rec["config"],Some(rec["report"]["geometry_model"]=="textile")) {
                            let changes=topology_changes(&old,&s);
                            if (old.hub_h-s.hub_h).abs()>1e-8{patches.insert("hub_h".into(),json!({"hint":format!("Hub: {:.2} → {:.2} mm.",old.hub_h,s.hub_h)}));}
                            if !changes.is_empty(){
                                edit_hint=format!("Structural changes: {}. History and geometry will be checked.",changes.join(", "));
                            }
                        }}
                    }
                    patches.insert("edit_action".into(),json!({"hint":edit_hint}));
                }
                patches.insert("flat_span".into(),json!({"hint":format!("Measured shaft: {:.2} mm. Enter a value strictly between {:.3} and {:.3} mm. Bore allowance is added separately.",s.shaft,s.shaft/2.0,s.shaft)}));
                let hint=summarize(&s,key!="n");
                patches.insert(key.into(),json!({"hint":hint}));
                if s.hub_h>0.0{patches.insert("hub_d".into(),json!({"hint":format!("Bore Ø {:.2} mm · Hub wall {:.2} mm.",s.shaft+s.fit,(s.hub_d-s.shaft-s.fit)/2.0)}));}
                patches.insert("width".into(),json!({"hint":format!("Wheel {:.2} mm · Total height {:.2} mm · Pocket Ø {:.2} mm.",s.w,s.w+s.hub_h,s.d+2.0*s.t)}));
                if s.screw{patches.insert("screw_d".into(),json!({"hint":format!("Unthreaded pilot. Minimum hub height {:.2} mm; radial wall must be at least 1.00 mm.",s.screw_d+2.0)}));}
                patches.insert("travel".into(),json!({"hint":format!("Nominal travel {:.4} mm per pulse; {:.0} pulses for this travel.",s.report["travel_per_microstep"].as_f64().unwrap_or(0.0),s.report["motor_microsteps_for_travel"].as_f64().unwrap_or(0.0))}));
                patches.insert("preset".into(),json!({"hint":format!("Bead {:.2} × {:.2} mm; pitch {:.2} mm; cord {:.2} mm.",s.report["ball_radial_diameter"].as_f64().unwrap_or(0.0),s.report["ball_tangential_length"].as_f64().unwrap_or(0.0),s.report["pitch"].as_f64().unwrap_or(0.0),s.report["cord_diameter"].as_f64().unwrap_or(0.0))}));
            }, Err(PluginError::InvalidInput(failure))=>{
                let hint=format!("Review {}: {}",failure.field,failure.reason);
                patches.insert(key.into(),json!({"hint":hint}));
                if ["candidate","micro","shaft","flat_span","width","hub_h","hub_d","screw_d","d","a","p","cord","clear","target_pitch_diameter","n"].contains(&failure.field.as_str())&&failure.field!=key{
                    let patch=patches.entry(failure.field).or_insert_with(||json!({}));
                    patch["hint"]=json!(failure.reason);
                }
            }, Err(_)=>{patches.insert(key.into(),json!({"hint":"Unable to calculate the wheel. Review your inputs."}));}
        }
        // SolidCraft 0.65 rejects the whole hook reply if any hint contains
        // a control character or exceeds 1024 UTF-8 bytes.
        for patch in patches.values_mut(){
            if let Some(hint)=patch["hint"].as_str(){
                let mut clean=String::new();
                for ch in hint.chars(){
                    let ch=if ch.is_control(){' '}else{ch};
                    if clean.len()+ch.len_utf8()>1024{break;}
                    clean.push(ch);
                }
                patch["hint"]=json!(clean);
            }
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
