//! Which triangles does a camera see? A plain z-buffer with triangle numbers.
//! live.py builds this with rustc and calls it.

/// `corners` holds x, y in pixels and 1/depth for each corner.
///
/// # Safety
/// `corners` must point to 9 numbers and `seen` to one byte per triangle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn visible(
    corners: *const f32,
    count: usize,
    w: usize,
    h: usize,
    seen: *mut u8,
) {
    // SAFETY: promised by the caller.
    let (corners, seen) = unsafe {
        (
            std::slice::from_raw_parts(corners.cast::<[[f32; 3]; 3]>(), count),
            std::slice::from_raw_parts_mut(seen, count),
        )
    };
    let mut nearest = vec![0_f32; w * h];
    let mut number = vec![u32::MAX; w * h];
    for (i, t) in corners.iter().enumerate() {
        let [[ax, ay, az], [bx, by, bz], [cx, cy, cz]] = t.map(|p| p.map(f64::from));
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area.abs() < 1e-9 || az <= 0. || bz <= 0. || cz <= 0. {
            continue;
        }
        let first = ay.min(by).min(cy).floor().max(0.);
        let last = ay.max(by).max(cy).ceil().min(h as f64 - 1.);
        let left = ax.min(bx).min(cx).floor().max(0.);
        let right = ax.max(bx).max(cx).ceil().min(w as f64 - 1.);
        // Along a row all three weights are linear in x.
        let (du, dv) = ((by - cy) / area, (cy - ay) / area);
        let step = [du, dv, -du - dv];
        let slope = step[0] * az + step[1] * bz + step[2] * cz;
        let mut y = first;
        while y <= last {
            let u = (bx * (cy - y) - (by - y) * cx) / area;
            let v = (cx * (ay - y) - (cy - y) * ax) / area;
            let start = [u, v, 1. - u - v];
            let (mut lo, mut hi) = (left, right);
            for (at, step) in start.into_iter().zip(step) {
                if step > 0. {
                    lo = lo.max(-at / step);
                } else if step < 0. {
                    hi = hi.min(-at / step);
                } else if at < 0. {
                    hi = -1.;
                }
            }
            if hi >= lo {
                let depth = start[0] * az + start[1] * bz + start[2] * cz;
                let row = y as usize * w;
                for x in lo.ceil() as usize..(hi.floor() + 1.).max(0.) as usize {
                    let d = (depth + slope * x as f64) as f32;
                    if d > nearest[row + x] {
                        nearest[row + x] = d;
                        number[row + x] = i as u32;
                    }
                }
            }
            y += 1.;
        }
    }
    for &i in number.iter().filter(|&&i| i != u32::MAX) {
        seen[i as usize] = 1;
    }
    // A sliver can pass between all pixels. Without it, the surface that it
    // belongs to would have a crack. So look for such ones that continue the
    // plane of what the nearest pixel shows.
    let plane = |t: &[[f32; 3]; 3]| {
        let [a, b, c] = t.map(|p| p.map(f64::from));
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
        let area = u[0] * v[1] - u[1] * v[0];
        let (du, dv) = (b[2] - a[2], c[2] - a[2]);
        let x = (du * v[1] - dv * u[1]) / area;
        let y = (dv * u[0] - du * v[0]) / area;
        (area, [x, y, a[2] - x * a[0] - y * a[1]])
    };
    let continues = |x: f32, y: f32, d: f32, side: f64| {
        let (column, row) = (x.round(), y.round());
        if !(column >= 0. && row >= 0. && column < w as f32 && row < h as f32) {
            return false;
        }
        let owner = number[row as usize * w + column as usize];
        if owner == u32::MAX {
            return false;
        }
        let (area, [p, q, r]) = plane(&corners[owner as usize]);
        let there = p * f64::from(x) + q * f64::from(y) + r;
        area * side > 0. && (f64::from(d) / there - 1.).abs() < 1e-5
    };
    for (t, seen) in corners.iter().zip(seen).filter(|(_, seen)| **seen == 0) {
        let [a, b, c] = *t;
        let side = plane(t).0;
        if a[2] <= 0. || b[2] <= 0. || c[2] <= 0. || side == 0. {
            continue;
        }
        let long = (0..3)
            .map(|k| (a[k] - b[k]).abs().max((b[k] - c[k]).abs()))
            .take(2)
            .fold(0., f32::max);
        let steps = (long / 2.).ceil().clamp(2., 200.);
        'look: for k in 0..=steps as usize {
            let s = k as f32 / steps;
            // From the middle of each edge to the opposite corner.
            for [a, b, c] in [[a, b, c], [b, c, a], [c, a, b]] {
                let p: [f32; 3] = std::array::from_fn(|i| (1. - s) * (a[i] + b[i]) / 2. + s * c[i]);
                if continues(p[0], p[1], p[2], side) {
                    *seen = 1;
                    break 'look;
                }
            }
        }
    }
}
