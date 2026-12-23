// Generated from the card store by `just card header`: notes go below the end marker.
//! Walltop Sentries {2}{G}
//! Creature — Human Soldier Ally, 2/3
//!
//! Reach, deathtouch
//! When this creature dies, if there's a Lesson card in your graveyard, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalltopSentries
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Lesson),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&gain_life(you(), 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
