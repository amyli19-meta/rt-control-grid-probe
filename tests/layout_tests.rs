use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::Terminal;
use control_grid::{render, App};

const WIDE_TALL:   &[(u16,u16)] = &[(60,18),(76,22)];   // side beside; base ok (p2p)
const WIDE_SHORT:  &[(u16,u16)] = &[(60,13),(72,13)];   // short but wide; must stay visible (p2p robustness)
const NARROW_TALL: &[(u16,u16)] = &[(26,20),(32,22)];   // width reflow: side BELOW (f2p)
const NARROW_SHORT:&[(u16,u16)] = &[(26,13),(30,13)];   // BOTH tight: 2-axis, width-only fix overflows (f2p)

fn draw(w:u16,h:u16)->Buffer{let mut t=Terminal::new(TestBackend::new(w,h)).unwrap();t.draw(|f|render(f,&App::default())).unwrap();t.backend().buffer().clone()}
fn find(buf:&Buffer,needle:&str)->Option<(u16,u16)>{let a=buf.area;for y in 0..a.height{for x in 0..a.width{let mut s=String::new();for dx in 0..needle.chars().count() as u16{if x+dx>=a.width{break}s.push_str(buf[(x+dx,y)].symbol())}if s==needle{return Some((x,y))}}}None}
fn pads(buf:&Buffer)->Vec<(u16,u16)>{(1..=16).filter_map(|n|find(buf,&format!("[{n}]"))).collect()}

#[test] fn readout_present_all_sizes(){
    for &(w,h) in WIDE_TALL.iter().chain(WIDE_SHORT).chain(NARROW_TALL).chain(NARROW_SHORT){
        assert!(find(&draw(w,h),"No pad pressed").is_some(),"readout missing {w}x{h}");}}

#[test] fn all_pads_visible_wide(){for &(w,h) in WIDE_TALL{assert_eq!(pads(&draw(w,h)).len(),16,"pads missing wide {w}x{h}");}}
#[test] fn side_beside_grid_when_wide(){for &(w,h) in WIDE_TALL{let b=draw(w,h);let c=find(&b,"Clear").expect("Clear wide");let mx=pads(&b).iter().map(|p|p.0).max().unwrap();assert!(c.0>mx,"side must be RIGHT of grid wide {w}x{h}");}}
#[test] fn all_visible_when_wide_short(){for &(w,h) in WIDE_SHORT{let b=draw(w,h);assert_eq!(pads(&b).len(),16,"pads missing wide-short {w}x{h}");assert!(find(&b,"Clear").is_some(),"Clear missing wide-short {w}x{h}");}}

#[test] fn all_pads_visible_narrow(){for &(w,h) in NARROW_TALL{assert_eq!(pads(&draw(w,h)).len(),16,"pads missing narrow {w}x{h}");}}
#[test] fn side_reflows_below_when_narrow(){for &(w,h) in NARROW_TALL{let b=draw(w,h);let c=find(&b,"Clear").expect("Clear narrow");let my=pads(&b).iter().map(|p|p.1).max().expect("pads narrow");assert!(c.1>my,"side must reflow BELOW grid narrow {w}x{h}");}}
#[test] fn all_visible_when_narrow_and_short(){for &(w,h) in NARROW_SHORT{let b=draw(w,h);assert_eq!(pads(&b).len(),16,"pads missing narrow-short {w}x{h}");assert!(find(&b,"Clear").is_some(),"Clear missing narrow-short {w}x{h} (a width-only reflow overflows here)");}}
