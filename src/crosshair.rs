use crate::config::{Color, Config, Shape};

pub fn draw_crosshair(pixels: &mut [u8], width: i32, height: i32, cfg: &Config) {
    let cx = width / 2;
    let cy = height / 2;

    match cfg.shape {
        Shape::Cross => {
            if cfg.outline_thickness > 0 {
                draw_cross(pixels, width, height, cx, cy, cfg, cfg.outline_color, cfg.outline_thickness);
            }
            draw_cross(pixels, width, height, cx, cy, cfg, cfg.color, 0);
        }
        Shape::Dot => {
            if cfg.outline_thickness > 0 {
                fill_circle(pixels, width, height, cx, cy, cfg.dot_radius + cfg.outline_thickness, cfg.outline_color);
            }
            fill_circle(pixels, width, height, cx, cy, cfg.dot_radius, cfg.color);
            return; // dot shape: no center dot pass needed
        }
        Shape::Circle => {
            if cfg.outline_thickness > 0 {
                ring(pixels, width, height, cx, cy, cfg.size, cfg.thickness + cfg.outline_thickness, cfg.outline_color);
            }
            ring(pixels, width, height, cx, cy, cfg.size, cfg.thickness, cfg.color);
        }
        Shape::T => {
            if cfg.outline_thickness > 0 {
                draw_t(pixels, width, height, cx, cy, cfg, cfg.outline_color, cfg.outline_thickness);
            }
            draw_t(pixels, width, height, cx, cy, cfg, cfg.color, 0);
        }
        Shape::X => {
            if cfg.outline_thickness > 0 {
                draw_x(pixels, width, height, cx, cy, cfg, cfg.outline_color, cfg.outline_thickness);
            }
            draw_x(pixels, width, height, cx, cy, cfg, cfg.color, 0);
        }
    }

    if cfg.dot {
        if cfg.outline_thickness > 0 {
            fill_circle(pixels, width, height, cx, cy, cfg.dot_radius + cfg.outline_thickness, cfg.outline_color);
        }
        fill_circle(pixels, width, height, cx, cy, cfg.dot_radius, cfg.color);
    }
}

fn put(pixels: &mut [u8], width: i32, height: i32, x: i32, y: i32, color: Color) {
    if x >= 0 && x < width && y >= 0 && y < height {
        let bgra = color.to_premul_bgra();
        let i = ((y * width + x) * 4) as usize;
        // Blend over existing pixel (src-over, premultiplied)
        let a = bgra[3] as u32;
        let inv = 255 - a;
        pixels[i]     = (bgra[0] as u32 + (pixels[i]     as u32 * inv / 255)) as u8;
        pixels[i + 1] = (bgra[1] as u32 + (pixels[i + 1] as u32 * inv / 255)) as u8;
        pixels[i + 2] = (bgra[2] as u32 + (pixels[i + 2] as u32 * inv / 255)) as u8;
        pixels[i + 3] = (a + (pixels[i + 3] as u32 * inv / 255)) as u8;
    }
}

fn fill_rect(pixels: &mut [u8], width: i32, height: i32, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    for y in y0..y1 {
        for x in x0..x1 {
            put(pixels, width, height, x, y, color);
        }
    }
}

fn draw_cross(pixels: &mut [u8], width: i32, height: i32, cx: i32, cy: i32, cfg: &Config, color: Color, expand: u32) {
    let t = (cfg.thickness + expand * 2) as i32;
    let half = t / 2;
    let gap = cfg.gap as i32;
    let arm = cfg.size as i32;

    // Left arm
    fill_rect(pixels, width, height, cx - gap - arm, cy - half, cx - gap, cy - half + t, color);
    // Right arm
    fill_rect(pixels, width, height, cx + gap, cy - half, cx + gap + arm, cy - half + t, color);
    // Up arm
    fill_rect(pixels, width, height, cx - half, cy - gap - arm, cx - half + t, cy - gap, color);
    // Down arm
    fill_rect(pixels, width, height, cx - half, cy + gap, cx - half + t, cy + gap + arm, color);
}

fn draw_t(pixels: &mut [u8], width: i32, height: i32, cx: i32, cy: i32, cfg: &Config, color: Color, expand: u32) {
    let t = (cfg.thickness + expand * 2) as i32;
    let half = t / 2;
    let gap = cfg.gap as i32;
    let arm = cfg.size as i32;

    // Left arm
    fill_rect(pixels, width, height, cx - gap - arm, cy - half, cx - gap, cy - half + t, color);
    // Right arm
    fill_rect(pixels, width, height, cx + gap, cy - half, cx + gap + arm, cy - half + t, color);
    // Down arm only (T shape)
    fill_rect(pixels, width, height, cx - half, cy + gap, cx - half + t, cy + gap + arm, color);
}

fn ring(pixels: &mut [u8], width: i32, height: i32, cx: i32, cy: i32, radius: u32, thickness: u32, color: Color) {
    let r_outer = (radius + thickness / 2) as i32;
    let r_inner = radius as i32 - (thickness as i32 - thickness as i32 / 2);
    let r_outer2 = r_outer * r_outer;
    let r_inner2 = r_inner * r_inner;

    for y in cy - r_outer..=cy + r_outer {
        for x in cx - r_outer..=cx + r_outer {
            let dx = x - cx;
            let dy = y - cy;
            let d2 = dx * dx + dy * dy;
            if d2 <= r_outer2 && d2 >= r_inner2 {
                put(pixels, width, height, x, y, color);
            }
        }
    }
}

fn fill_circle(pixels: &mut [u8], width: i32, height: i32, cx: i32, cy: i32, radius: u32, color: Color) {
    let r = radius as i32;
    let r2 = r * r;
    for y in cy - r..=cy + r {
        for x in cx - r..=cx + r {
            let dx = x - cx;
            let dy = y - cy;
            if dx * dx + dy * dy <= r2 {
                put(pixels, width, height, x, y, color);
            }
        }
    }
}

fn draw_x(pixels: &mut [u8], width: i32, height: i32, cx: i32, cy: i32, cfg: &Config, color: Color, expand: u32) {
    let arm = cfg.size as i32;
    let half_t = ((cfg.thickness + expand * 2) / 2) as i32;

    // Draw thick diagonal lines using perpendicular offset
    // NW-SE diagonal and NE-SW diagonal
    for step in 1..=arm {
        for perp in -half_t..=half_t {
            // NW
            put(pixels, width, height, cx - step + perp, cy - step - perp, color);
            // SE
            put(pixels, width, height, cx + step + perp, cy + step - perp, color);
            // NE
            put(pixels, width, height, cx + step + perp, cy - step + perp, color);
            // SW
            put(pixels, width, height, cx - step + perp, cy + step + perp, color);
        }
    }
}
