// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayward Angel {4}{W}{W}
//! Creature — Angel Horror, 4/4
//!
//! Flying, vigilance
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets
//! +3/+3, is black, has trample, and has "At the beginning of your upkeep, sacrifice a creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::WaywardAngel
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(THRESHOLD),
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::SetColors(Colors::BLACK),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::grant(0),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
        ),
    ])
    .card();
