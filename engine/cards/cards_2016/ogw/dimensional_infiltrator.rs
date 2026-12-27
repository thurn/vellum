// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimensional Infiltrator {1}{U}
//! Creature — Eldrazi, 2/1
//!
//! Devoid (This card has no color.)
//! Flash
//! Flying
//! {1}{C}: Target opponent exiles the top card of their library. If it's a land card, you may
//! return this creature to its owner's hand. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimensionalInfiltrator
    .keywords(
        Keywords::DEVOID
            .union(Keywords::FLASH)
            .union(Keywords::FLYING),
    )
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{C}")))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(top_of_library(&target_player(), 1)),
            if_then(
                Condition::Is(those(), Filter::Types(Types::LAND)),
                &may(you(), &return_to_hand(this())),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
