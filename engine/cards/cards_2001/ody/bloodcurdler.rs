// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodcurdler {1}{B}
//! Creature — Horror, 1/1
//!
//! Flying
//! At the beginning of your upkeep, mill a card.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has "At the beginning of your end step, exile two cards from your graveyard."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::Bloodcurdler
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(THRESHOLD),
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            choose_cards_among(you(), graveyard_of(&Players::You), 2),
            exile(those()),
        ])),
    ])
    .card();
