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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneValueError {
    InvalidValue,
}

#[cfg(test)]
mod tests {
    use super::RatGenome;
    use super::GeneValue;

    #[test]
    fn new_gene_value_with_valid_value() {
        let gene_value = GeneValue::new(0.5);
        assert!(gene_value.is_ok());
    }

    #[test]
    fn new_gene_value_with_invalid_value() {
        let gene_value = GeneValue::new(-0.5);
        assert!(gene_value.is_err());
    }

    #[test]
    fn new_genome_with_valid_values() {
        let genome = RatGenome::new(0.5, 0.5, 0.5, 0.5, 0.5);
        assert!(genome.is_ok());
    }

    #[test]
    fn new_genome_with_invalid_values() {
        let genome = RatGenome::new(-0.5, 0.5, 0.5, 0.5, 0.5);
        assert!(genome.is_err());
    }
}
