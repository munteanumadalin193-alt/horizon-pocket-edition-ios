type Point = [f64; 3];
type Voxel = [i32; 3];

fn cell(point: Point) -> Voxel {
    point.map(|value| value.floor() as i32)
}

/// Walk positive-length voxel intervals, excluding the eye and target cells.
fn first_wall(from: Point, to: Point, opaque: &mut impl FnMut(Voxel) -> bool) -> Option<Voxel> {
    let mut at = cell(from);
    let end = cell(to);
    let delta: Point = std::array::from_fn(|i| to[i] - from[i]);
    let step: Voxel = delta.map(|d| if d < 0.0 { -1 } else { 1 });
    let stride = delta.map(|d| 1.0 / d.abs());
    let mut next: Point = std::array::from_fn(|i| {
        if delta[i] == 0.0 {
            return f64::INFINITY;
        }
        let boundary = f64::from(at[i]) + f64::from(step[i] > 0);
        (boundary - from[i]) / delta[i]
    });
    while at != end {
        let t = next[0].min(next[1]).min(next[2]);
        if t >= 1.0 {
            break;
        }
        for i in 0..3 {
            if next[i] == t {
                at[i] += step[i];
                next[i] += stride[i];
            }
        }
        if at != end && opaque(at) {
            return Some(at);
        }
    }
    None
}

pub(super) fn hidden(
    from: Point,
    min: Point,
    max: Point,
    distance: f64,
    margin: f64,
    mut opaque: impl FnMut(Voxel) -> bool,
) -> bool {
    // Minecraft world coordinates fit well within the voxel integer range.
    if from
        .into_iter()
        .chain(min)
        .chain(max)
        .any(|v| !v.is_finite() || v.abs() > 32_000_000.0)
        || (0..3).any(|i| min[i] > max[i])
    {
        return false;
    }
    let nearest: f64 = (0..3)
        .map(|i| (from[i] - from[i].clamp(min[i], max[i])).powi(2))
        .sum();
    let center: Point = std::array::from_fn(|i| (min[i] + max[i]) * 0.5);
    let delta: Point = std::array::from_fn(|i| center[i] - from[i]);
    let center_distance: f64 = delta.into_iter().map(|v| v * v).sum();
    if nearest <= 16.0 || center_distance > distance * distance || opaque(cell(from)) {
        return false;
    }
    let corners: [Point; 8] = std::array::from_fn(|corner| {
        std::array::from_fn(|i| {
            if corner & (1 << i) == 0 {
                min[i] - margin
            } else {
                max[i] + margin
            }
        })
    });
    // Large effects are deliberately left to Horizon's regular renderer.
    if (0..3).any(|i| corners[7][i] - corners[0][i] > 16.0) {
        return false;
    }
    let Some(wall) = first_wall(from, center, &mut opaque) else {
        return false;
    };
    if corners
        .iter()
        .any(|&corner| first_wall(from, corner, &mut opaque).is_none())
    {
        return false;
    }

    // Nine blocked rays can still miss a window. Verify a fully opaque slice
    // between the eye and the whole box before suppressing the draw.
    let axis = (0..3)
        .max_by(|&a, &b| delta[a].abs().total_cmp(&delta[b].abs()))
        .unwrap();
    let plane = f64::from(wall[axis]) + 0.5;
    let a = (axis + 1) % 3;
    let b = (axis + 2) % 3;
    let mut low = [i32::MAX; 3];
    let mut high = [i32::MIN; 3];
    for corner in corners {
        let t = (plane - from[axis]) / (corner[axis] - from[axis]);
        if !(0.0 < t && t < 1.0) {
            return false;
        }
        for i in [a, b] {
            let project = from[i] + t * (corner[i] - from[i]);
            // Include both cells at a boundary and tolerate floating-point roundoff.
            low[i] = low[i].min((project - 1e-7).floor() as i32);
            high[i] = high[i].max((project + 1e-7).floor() as i32);
        }
    }
    let mut voxel = wall;
    for u in low[a]..=high[a] {
        voxel[a] = u;
        for v in low[b]..=high[b] {
            voxel[b] = v;
            if !opaque(voxel) {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dda_checks_open_blocked_and_reversed_rays() {
        let from = [-5.5, 0.5, 0.5];
        let to = [6.5, 0.5, 0.5];
        let mut wall = |p| p == [-2, 0, 0];
        assert_eq!(first_wall(from, to, &mut wall), Some([-2, 0, 0]));
        assert_eq!(first_wall(to, from, &mut wall), Some([-2, 0, 0]));
        assert_eq!(first_wall(from, to, &mut |_| false), None);
        assert_eq!(first_wall(from, to, &mut |p| p == cell(to)), None);
    }

    #[test]
    fn a_window_between_samples_keeps_the_box_visible() {
        let from = [0.5, 0.5, 0.5];
        let min = [10.0, -4.0, -4.0];
        let max = [11.0, 4.0, 4.0];
        assert!(hidden(from, min, max, 64.0, 0.0, |p| p[0] == 6));
        assert!(!hidden(from, min, max, 64.0, 0.0, |p| p[0] == 6 && p != [6, 1, 0]));
    }
}
