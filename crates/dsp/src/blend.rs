//! Small linear voice parts: a VCA linear in its control voltage, a crossfade between two
//! signals, and the mix of two trigger streams into one velocity.

/// Linear VCA: gain `cv_v / unity_v`, clamped to 0..1 (0 V and below silent).
#[inline]
pub fn vca_linear(x: f32, cv_v: f32, unity_v: f32) -> f32 {
    x * (cv_v / unity_v).clamp(0.0, 1.0)
}

/// Linear crossfade: `pos` 0 gives `a`, 1 gives `b` (clamped).
#[inline]
pub fn crossfade(a: f32, b: f32, pos: f32) -> f32 {
    let p = pos.clamp(0.0, 1.0);
    a * (1.0 - p) + b * p
}

/// Two trigger streams into one velocity: stream 1 at `1 − m`, stream 2 at `m`
/// (`m` 0..1); hits in the same instant add, limited to 1. `None` when neither hit or
/// the hits carry no velocity.
#[inline]
pub fn trigger_mix(m: f32, hit1: bool, hit2: bool) -> Option<f32> {
    let m = m.clamp(0.0, 1.0);
    let v = f32::from(u8::from(hit1)) * (1.0 - m) + f32::from(u8::from(hit2)) * m;
    (v > 0.0).then_some(v.min(1.0))
}
