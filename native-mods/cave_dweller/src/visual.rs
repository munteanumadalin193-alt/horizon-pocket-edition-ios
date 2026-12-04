//! Geometry and keyframes converted from the pinned MIT-licensed upstream assets.
use mod_api::{BlockEntityDrawContext, EntityRenderState, EntityRenderer};
const TEXTURE: &str = "cave_dweller:entity/cave_dweller";
struct Bone { parent: i32, pivot: [f32;3], rotation: [f32;3], cubes: &'static [Cube] }
struct Cube { origin: [f32;3], size: [f32;3], pivot: [f32;3], rotation: [f32;3], uv: [[f32;4];6] }
struct Track { bone: usize, channel: usize, keys: &'static [(f32,[f32;3])] }
struct Clip { length: f32, tracks: &'static [Track] }
include!("visual_data.rs");

fn add(a:[f32;3], b:[f32;3])->[f32;3] { std::array::from_fn(|i| a[i]+b[i]) }
fn blocks(a:[f32;3])->[f32;3] { a.map(|v|v/16.0) }
fn rotate(draw:&mut dyn BlockEntityDrawContext, r:[f32;3], p:[f32;3]) {
    for i in (0..3).rev() {
        let mut axis=[0.0;3]; axis[i]=1.0;
        draw.rotate_about(axis,r[i],blocks(p));
    }
}
fn sample(keys:&[(f32,[f32;3])], t:f32)->[f32;3] {
    for pair in keys.windows(2) {
        let (a,x)=pair[0]; let (b,y)=pair[1];
        if t<=b { let w=((t-a)/(b-a).max(0.00001)).clamp(0.0,1.0); return std::array::from_fn(|i|x[i]+(y[i]-x[i])*w); }
    }
    keys[keys.len()-1].1
}
fn bone(draw:&mut dyn BlockEntityDrawContext, index:usize, clip:&Clip, t:f32, tint:u32)->bool {
    let b=&BONES[index];
    let mut r=b.rotation; let mut pos=[0.0;3]; let mut scale=[1.0;3];
    for track in clip.tracks.iter().filter(|tr|tr.bone==index) {
        let v=sample(track.keys,t);
        match track.channel { 0=>r=add(r,v),1=>pos=v,_=>scale=v }
    }
    draw.push();
    draw.translate(blocks(pos));
    rotate(draw,r,b.pivot);
    draw.translate(blocks(b.pivot)); draw.scale(scale); draw.translate(blocks(b.pivot.map(|v|-v)));
    let mut ok=true;
    for c in b.cubes {
        draw.push(); rotate(draw,c.rotation,c.pivot);
        let [x,y,z]=blocks(c.origin); let [x1,y1,z1]=blocks(add(c.origin,c.size));
        let faces=[
            [[x1,y1,z],[x1,y,z],[x,y,z],[x,y1,z]],
            [[x,y1,z1],[x,y,z1],[x1,y,z1],[x1,y1,z1]],
            [[x,y1,z],[x,y,z],[x,y,z1],[x,y1,z1]],
            [[x1,y1,z1],[x1,y,z1],[x1,y,z],[x1,y1,z]],
            [[x,y1,z],[x,y1,z1],[x1,y1,z1],[x1,y1,z]],
            [[x,y,z1],[x,y,z],[x1,y,z],[x1,y,z1]],
        ];
        for (i,face) in faces.into_iter().enumerate() { ok &= draw.quad(TEXTURE,face,c.uv[i],tint); }
        draw.pop();
    }
    for (i,child) in BONES.iter().enumerate() { if child.parent==index as i32 { ok &= bone(draw,i,clip,t,tint); } }
    draw.pop(); ok
}
pub(crate) struct DwellerRenderer;
impl EntityRenderer for DwellerRenderer {
    fn submit(&self, entity:&EntityRenderState, draw:&mut dyn BlockEntityDrawContext)->Result<(),String> {
        let Some(living)=entity.living else { return Ok(()) };
        let speed=living.walk_animation_speed;
        let clip=if speed<0.05 { &CALM_IDLE } else if speed<0.55 { &CALM_MOVE } else { &NEW_RUN };
        let t=(entity.age/20.0).rem_euclid(clip.length);
        draw.push();
        draw.rotate_about([0.0,1.0,0.0],-living.body_rot,[0.0;3]);
        draw.scale([living.scale;3]);
        let ok=bone(draw,0,clip,t,if living.has_red_overlay {0xff8888} else {0xffffff});
        draw.pop();
        if ok { Ok(()) } else { Err("Cave Dweller texture missing from atlas".into()) }
    }
}
