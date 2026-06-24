#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RatMood {
    Calm,
    Playful,
    Curious,
    Smug,
    Sleepy,
    Fussy,
}

impl RatMood {
    pub const ALL: [RatMood; 6] = [
        RatMood::Calm,
        RatMood::Playful,
        RatMood::Curious,
        RatMood::Smug,
        RatMood::Sleepy,
        RatMood::Fussy,
    ];
}

#[cfg(test)]
mod tests {
    use super::RatMood;

    #[test]
    fn mood_set_contains_six_moods() {
        assert_eq!(RatMood::ALL.len(), 6);
    }
}
