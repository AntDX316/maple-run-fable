use std::cell::RefCell;
thread_local! {static BYTES:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};}
#[no_mangle]
pub extern "C" fn reserve(length: usize) -> *mut u8 {
    BYTES.with(|v| {
        let mut v = v.borrow_mut();
        v.resize(length, 0);
        v.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn normals(width: usize, height: usize, strength: f64) {
    BYTES.with(|v| {
        let mut pixels = v.borrow_mut();
        let luminance: Vec<f64> = pixels
            .chunks_exact(4)
            .map(|p| (p[0] as f64 * 0.3 + p[1] as f64 * 0.59 + p[2] as f64 * 0.11) / 255.)
            .collect();
        for y in 0..height {
            let north = (y + height - 1) % height * width;
            let south = (y + 1) % height * width;
            let row = y * width;
            for x in 0..width {
                let dx = (luminance[row + (x + 1) % width]
                    - luminance[row + (x + width - 1) % width])
                    * strength;
                let dy = (luminance[south + x] - luminance[north + x]) * strength;
                let length = (dx * dx + dy * dy + 1.).sqrt();
                let byte = |a: f64| ((a / length * 0.5 + 0.5) * 255.).round_ties_even() as u8;
                let i = (row + x) * 4;
                pixels[i..i + 4].copy_from_slice(&[byte(-dx), byte(dy), byte(1.), 255]);
            }
        }
    });
}
