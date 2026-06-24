use std::time::SystemTime;

use super::bond::Bond;
use super::genome::RatGenome;
use super::identity::{RatId, UserId};
use super::state::RatState;

#[derive(Debug, Clone, PartialEq)]
pub struct Rat {
    pub id: RatId,
    pub owner_user_id: UserId,
    pub name: String,
    pub created_at: SystemTime,
    pub genome: RatGenome,
    pub state: RatState,
    pub bond: Bond,
}
