use super::mood::RatMood;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RatState {
    pub mood: RatMood,
    pub energy: StateValue,
    pub comfort: StateValue,
    pub enrichment: StateValue,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StateValue {
    value: f32,
}

impl StateValue {
    pub fn new(value: f32) -> Result<Self, StateValueError> {
        if !(0.0..=1.0).contains(&value) {
            return Err(StateValueError::InvalidValue);
        }

        Ok(Self { value })
    }

    pub fn value(self) -> f32 {
        self.value
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateValueError {
    InvalidValue,
}

#[cfg(test)]
mod tests {
    use super::{StateValue, StateValueError};

    #[test]
    fn state_value_accepts_bounds() {
        assert_eq!(StateValue::new(0.0).map(StateValue::value), Ok(0.0));
        assert_eq!(StateValue::new(1.0).map(StateValue::value), Ok(1.0));
    }

    #[test]
    fn state_value_rejects_values_outside_bounds_and_nan() {
        assert_eq!(StateValue::new(-0.1), Err(StateValueError::InvalidValue));
        assert_eq!(StateValue::new(1.1), Err(StateValueError::InvalidValue));
        assert_eq!(
            StateValue::new(f32::NAN),
            Err(StateValueError::InvalidValue)
        );
    }
}
