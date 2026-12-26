use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewRating {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flashcard {
    pub id: String,
    pub deck: String,
    pub question: String,
    pub answer: String,
    pub interval_days: u32,
    pub ease: f32,
    pub reps: u32,
    pub due_at: i64,
}

impl Flashcard {
    pub fn review(&mut self, rating: ReviewRating, now_secs: i64) {
        let (next_interval, ease_delta) = match rating {
            ReviewRating::Again => (1, -0.2),
            ReviewRating::Hard => (
                (self.interval_days.max(1) as f32 * 1.2).ceil() as u32,
                -0.15,
            ),
            ReviewRating::Good => {
                let days = match self.reps {
                    0 => 1,
                    1 => 6,
                    _ => (self.interval_days as f32 * self.ease).round().max(1.0) as u32,
                };
                (days, 0.0)
            }
            ReviewRating::Easy => (
                (self.interval_days.max(1) as f32 * self.ease * 1.3)
                    .round()
                    .max(4.0) as u32,
                0.15,
            ),
        };
        self.interval_days = next_interval;
        self.ease = (self.ease + ease_delta).clamp(1.3, 3.0);
        self.reps = if rating == ReviewRating::Again {
            0
        } else {
            self.reps + 1
        };
        self.due_at = now_secs + (next_interval as i64 * 86_400);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sm2_schedules_intervals() {
        let mut c = Flashcard {
            id: "c1".into(),
            deck: "General".into(),
            question: "2+2?".into(),
            answer: "4".into(),
            interval_days: 0,
            ease: 2.5,
            reps: 0,
            due_at: 0,
        };
        c.review(ReviewRating::Good, 0);
        assert_eq!(c.interval_days, 1);
        c.review(ReviewRating::Good, 86_400);
        assert_eq!(c.interval_days, 6);
    }
}
