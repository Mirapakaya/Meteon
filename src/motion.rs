#![allow(dead_code)]
/// Interruptible motion helpers honoring the user's reduced-motion preference.
#[derive(Debug, Clone, Copy)]
pub struct MotionSpec {
    pub popover_ms: u32,
    pub pill_ms: u32,
    pub sheet_ms: u32,
    pub screen_push_ms: u32,
    pub reduced: bool,
}

impl MotionSpec {
    pub const fn new(reduced: bool) -> Self {
        if reduced {
            Self {
                popover_ms: 0,
                pill_ms: 0,
                sheet_ms: 0,
                screen_push_ms: 0,
                reduced: true,
            }
        } else {
            Self {
                popover_ms: 150,
                pill_ms: 200,
                sheet_ms: 260,
                screen_push_ms: 300,
                reduced: false,
            }
        }
    }

    pub fn progress(&self, elapsed_ms: f32, duration_ms: u32) -> f32 {
        if self.reduced || duration_ms == 0 {
            return 1.0;
        }
        (elapsed_ms / duration_ms as f32).clamp(0.0, 1.0)
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let x = 1.0 - t.clamp(0.0, 1.0);
    1.0 - x * x * x
}

pub fn ease_in_out_cubic(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

/// Critically damped spring step (used for sheets & drag-to-dismiss settle).
#[derive(Debug, Clone, Copy)]
pub struct SpringState {
    pub value: f32,
    pub velocity: f32,
}

impl SpringState {
    pub fn step(&mut self, target: f32, dt_secs: f32, stiffness: f32, damping: f32) -> f32 {
        let dt = dt_secs.clamp(0.0, 0.05);
        let force = (target - self.value) * stiffness;
        let drag = -self.velocity * damping;
        self.velocity += (force + drag) * dt;
        self.value += self.velocity * dt;
        self.value
    }

    pub fn is_settled(&self, target: f32) -> bool {
        (self.value - target).abs() < 0.002 && self.velocity.abs() < 0.002
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_snaps_and_spring_converges() {
        let m = MotionSpec::new(true);
        assert_eq!(m.progress(10.0, 300), 1.0);
        let normal = MotionSpec::new(false);
        assert!((normal.progress(150.0, 300) - 0.5).abs() < 1e-4);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert!(ease_out_cubic(0.5) > 0.5);

        let mut sp = SpringState {
            value: 0.0,
            velocity: 0.0,
        };
        for _ in 0..120 {
            sp.step(1.0, 1.0 / 60.0, 180.0, 26.0);
        }
        assert!(sp.is_settled(1.0));
    }
}
