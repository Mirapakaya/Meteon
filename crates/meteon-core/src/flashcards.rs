use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewRating {
    Again,
    Hard,
    Good,
    Easy,
}

impl ReviewRating {
    pub const ALL: &'static [ReviewRating] = &[
        ReviewRating::Again,
        ReviewRating::Hard,
        ReviewRating::Good,
        ReviewRating::Easy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ReviewRating::Again => "Again",
            ReviewRating::Hard => "Hard",
            ReviewRating::Good => "Good",
            ReviewRating::Easy => "Easy",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub fn next_interval_days(&self, rating: ReviewRating) -> (u32, f32) {
        match rating {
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
        }
    }

    pub fn review(&mut self, rating: ReviewRating, now_secs: i64) {
        let (next_interval, ease_delta) = self.next_interval_days(rating);
        self.interval_days = next_interval;
        self.ease = (self.ease + ease_delta).clamp(1.3, 3.0);
        self.reps = if rating == ReviewRating::Again {
            0
        } else {
            self.reps + 1
        };
        self.due_at = now_secs + (next_interval as i64 * 86_400);
    }

    pub fn is_due(&self, now_secs: i64) -> bool {
        self.due_at <= now_secs
    }
}

pub fn list_decks(cards: &[Flashcard]) -> Vec<String> {
    let mut set = BTreeSet::new();
    for c in cards {
        let d = c.deck.trim();
        if !d.is_empty() {
            set.insert(d.to_string());
        }
    }
    set.into_iter().collect()
}

pub fn filter_cards<'a>(cards: &'a [Flashcard], deck: Option<&str>) -> Vec<&'a Flashcard> {
    cards
        .iter()
        .filter(|c| deck.is_none_or(|d| c.deck == d))
        .collect()
}

pub fn due_count(cards: &[Flashcard], deck: Option<&str>, now_secs: i64) -> usize {
    filter_cards(cards, deck)
        .into_iter()
        .filter(|c| c.is_due(now_secs))
        .count()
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
        assert_eq!(c.next_interval_days(ReviewRating::Good).0, 1);
        c.review(ReviewRating::Good, 0);
        assert_eq!(c.interval_days, 1);
        assert_eq!(c.next_interval_days(ReviewRating::Good).0, 6);
        c.review(ReviewRating::Good, 86_400);
        assert_eq!(c.interval_days, 6);
    }
}
