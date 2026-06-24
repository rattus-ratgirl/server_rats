#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatAction {
    Pet,
    Play,
    Treat,
    Explore,
}

impl RatAction {
    pub const ALL: [RatAction; 4] = [
        RatAction::Pet,
        RatAction::Play,
        RatAction::Treat,
        RatAction::Explore,
    ];
}

#[cfg(test)]
mod tests {
    use super::RatAction;

    #[test]
    fn action_set_contains_four_actions() {
        assert_eq!(RatAction::ALL.len(), 4);
    }
}
