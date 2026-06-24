#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RatGenome {
    cuddliness: GeneValue,
    curiosity: GeneValue,
    playfulness: GeneValue,
    boldness: GeneValue,
    mischief: GeneValue,
}

impl RatGenome {
    pub fn new(
        cuddliness: f32,
        curiosity: f32,
        playfulness: f32,
        boldness: f32,
        mischief: f32,
    ) -> Result<Self, GeneValueError> {
        Ok(Self {
            cuddliness: GeneValue::new(cuddliness)?,
            curiosity: GeneValue::new(curiosity)?,
            playfulness: GeneValue::new(playfulness)?,
            boldness: GeneValue::new(boldness)?,
            mischief: GeneValue::new(mischief)?,
        })
    }

    pub const fn balanced() -> Self {
        Self {
            cuddliness: GeneValue::NEUTRAL,
            curiosity: GeneValue::NEUTRAL,
            playfulness: GeneValue::NEUTRAL,
            boldness: GeneValue::NEUTRAL,
            mischief: GeneValue::NEUTRAL,
        }
    }
}

#[derive(Clone, Debug, Copy, PartialEq)]
pub struct GeneValue {
    value: f32,
}

impl GeneValue {
    pub fn new(value: f32) -> Result<Self, GeneValueError> {
        if !(0.0..=1.0).contains(&value) {
            return Err(GeneValueError::InvalidValue);
        }
        Ok(Self { value })
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub const NEUTRAL: Self = Self { value: 0.5 };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneValueError {
    InvalidValue,
}

#[cfg(test)]
mod tests {
    use super::GeneValue;
    use super::GeneValueError;
    use super::RatGenome;

    #[test]
    fn gene_value_accepts_lower_bound() {
        assert_eq!(GeneValue::new(0.0), Ok(GeneValue { value: 0.0 }));
    }

    #[test]
    fn gene_value_accepts_upper_bound() {
        assert_eq!(GeneValue::new(1.0), Ok(GeneValue { value: 1.0 }));
    }

    #[test]
    fn gene_value_accepts_midpoint() {
        assert_eq!(GeneValue::new(0.5), Ok(GeneValue { value: 0.5 }));
    }

    #[test]
    fn gene_value_rejects_value_below_lower_bound() {
        assert_eq!(GeneValue::new(-0.1), Err(GeneValueError::InvalidValue));
    }

    #[test]
    fn gene_value_rejects_value_above_upper_bound() {
        assert_eq!(GeneValue::new(1.1), Err(GeneValueError::InvalidValue));
    }

    #[test]
    fn gene_value_rejects_nan() {
        assert_eq!(GeneValue::new(f32::NAN), Err(GeneValueError::InvalidValue));
    }

    #[test]
    fn gene_value_exposes_inner_value() {
        let gene_value = GeneValue::new(0.75);

        assert_eq!(gene_value.map(|value| value.value()), Ok(0.75));
    }

    #[test]
    fn new_genome_preserves_values_in_the_correct_fields() {
        let genome = RatGenome::new(0.1, 0.2, 0.3, 0.4, 0.5);

        assert_eq!(
            genome,
            Ok(RatGenome {
                cuddliness: GeneValue { value: 0.1 },
                curiosity: GeneValue { value: 0.2 },
                playfulness: GeneValue { value: 0.3 },
                boldness: GeneValue { value: 0.4 },
                mischief: GeneValue { value: 0.5 },
            })
        );
    }

    #[test]
    fn new_genome_rejects_any_invalid_gene_value() {
        assert!(RatGenome::new(-0.1, 0.5, 0.5, 0.5, 0.5).is_err());
        assert!(RatGenome::new(0.5, -0.1, 0.5, 0.5, 0.5).is_err());
        assert!(RatGenome::new(0.5, 0.5, -0.1, 0.5, 0.5).is_err());
        assert!(RatGenome::new(0.5, 0.5, 0.5, -0.1, 0.5).is_err());
        assert!(RatGenome::new(0.5, 0.5, 0.5, 0.5, -0.1).is_err());
    }

    #[test]
    fn balanced_genome_uses_neutral_gene_values() {
        assert_eq!(
            RatGenome::balanced(),
            RatGenome {
                cuddliness: GeneValue::NEUTRAL,
                curiosity: GeneValue::NEUTRAL,
                playfulness: GeneValue::NEUTRAL,
                boldness: GeneValue::NEUTRAL,
                mischief: GeneValue::NEUTRAL,
            }
        );
    }
}
