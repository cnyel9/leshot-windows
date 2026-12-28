fn main() {
    #[cfg(windows)]
    {
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
        let icon_path = std::path::Path::new(&out_dir).join("leshot.ico");
        std::fs::write(&icon_path, make_icon()).expect("write generated LeShot icon");
        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon_path.to_str().expect("icon path utf8"));
        res.set("ProductName", "LeShot");
        res.set("FileDescription", "LeShot screenshot anotasi tanpa tray");
        res.set("CompanyName", "Levv");
        res.compile().expect("compile Windows resources");
    }
}
#[cfg(windows)]
fn make_icon() -> Vec<u8> {
    let size: i32 = 64;
    let mut xor = Vec::with_capacity((size * size * 4) as usize);
    for y in (0..size).rev() { for x in 0..size { let (r,g,b,a)=pixel(x,y,size); xor.extend_from_slice(&[b,g,r,a]); } }
    let mask_row = ((size + 31) / 32 * 4) as usize;
    let and_mask = vec![0u8; mask_row * size as usize];
    let image_size = 40 + xor.len() + and_mask.len();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); out.extend_from_slice(&1u16.to_le_bytes()); out.extend_from_slice(&1u16.to_le_bytes());
    out.push(size as u8); out.push(size as u8); out.push(0); out.push(0);
    out.extend_from_slice(&1u16.to_le_bytes()); out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&(image_size as u32).to_le_bytes()); out.extend_from_slice(&22u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes()); out.extend_from_slice(&size.to_le_bytes()); out.extend_from_slice(&(size*2).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); out.extend_from_slice(&32u16.to_le_bytes()); out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(image_size as u32).to_le_bytes()); out.extend_from_slice(&0i32.to_le_bytes()); out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&xor); out.extend_from_slice(&and_mask); out
}
#[cfg(windows)]
fn pixel(x:i32,y:i32,size:i32)->(u8,u8,u8,u8){
    let m=4; if x<m||y<m||x>=size-m||y>=size-m {return (0,0,0,0);}
    let corner=14; let thick=5;
    let in_x=(m..m+corner).contains(&x)||(size-m-corner..size-m).contains(&x);
    let in_y=(m..m+corner).contains(&y)||(size-m-corner..size-m).contains(&y);
    let edge_x=x<m+thick||x>=size-m-thick; let edge_y=y<m+thick||y>=size-m-thick;
    if (in_x&&edge_y)||(in_y&&edge_x){return (245,245,247,255);}
    let dx=x-size/2; let dy=y-size/2; if dx*dx+dy*dy<=49{return (10,132,255,255);}
    (22,22,24,255)
}
