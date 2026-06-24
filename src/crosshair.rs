pub fn draw_crosshair(pixels: &mut [u8], width: i32, height: i32) {
    // BGRA, premultiplied — at full opacity premultiplied == straight
    const COLOR: [u8; 4] = [0, 255, 0, 255]; // green
    const THICKNESS: i32 = 2;
    const ARM_LEN: i32 = 10;
    const GAP: i32 = 4;

    let cx = width / 2;
    let cy = height / 2;
    let half = THICKNESS / 2;

    let mut put = |x: i32, y: i32| {
        if x >= 0 && x < width && y >= 0 && y < height {
            let i = ((y * width + x) * 4) as usize;
            pixels[i..i + 4].copy_from_slice(&COLOR);
        }
    };

    for t in -half..half {
        // horizontal arms
        for x in cx - GAP - ARM_LEN..cx - GAP {
            put(x, cy + t);
        }
        for x in cx + GAP..cx + GAP + ARM_LEN {
            put(x, cy + t);
        }
        // vertical arms
        for y in cy - GAP - ARM_LEN..cy - GAP {
            put(cx + t, y);
        }
        for y in cy + GAP..cy + GAP + ARM_LEN {
            put(cx + t, y);
        }
    }
}
