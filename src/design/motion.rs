#![allow(dead_code)]
//! Motion durations, easing curves, and spring helpers honoring reduced motion.

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct MotionSpec {
    pub popover_ms: u64,
    pub pill_ms: u64,
    pub sheet_ms: u64,
    pub push_ms: u64,
    pub reduced: bool,
}

impl MotionSpec {
    pub const fn new(reduced: bool) -> Self {
        if reduced {
            Self {
                popover_ms: 0,
                pill_ms: 0,
                sheet_ms: 0,
                push_ms: 0,
                reduced: true,
            }
        } else {
            Self {
                popover_ms: 150,
                pill_ms: 200,
                sheet_ms: 260,
                push_ms: 300,
                reduced: false,
            }
        }
    }
}

#[allow(dead_code)]
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

#[allow(dead_code)]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}
