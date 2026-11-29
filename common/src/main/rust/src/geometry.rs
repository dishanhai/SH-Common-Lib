//! Two-dimensional coordinate conversions. Angles are in radians.

pub fn polar_to_cartesian([radius, angle]: [f64; 2]) -> [f64; 2] {
    [radius * angle.cos(), radius * angle.sin()]
}

/// Returns a non-negative radius and an angle in `[-π, π]`. The origin has angle zero.
pub fn cartesian_to_polar([x, y]: [f64; 2]) -> [f64; 2] {
    if x == 0.0 && y == 0.0 {
        return [0.0, 0.0];
    }
    [x.hypot(y), y.atan2(x)]
}

/// Converts the caller's points in place, without a fixed batch limit or allocation.
pub fn polar_to_cartesian_in_place(points: &mut [[f64; 2]]) {
    for point in points {
        *point = polar_to_cartesian(*point);
    }
}

pub fn cartesian_to_polar_in_place(points: &mut [[f64; 2]]) {
    for point in points {
        *point = cartesian_to_polar(*point);
    }
}
