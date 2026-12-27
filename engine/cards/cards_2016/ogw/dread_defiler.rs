// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Defiler {6}{B}
//! Creature — Eldrazi, 6/8
//!
//! Devoid (This card has no color.)
//! {3}{C}, Exile a creature card from your graveyard: Target opponent loses life equal to the
//! exiled card's power. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadDefiler
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{C}"),
        &[CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .target(&TargetSpec::opponent())
    .effect(&Effect::LoseLife {
        player: target_player(),
        amount: Amount::Power(Objects::Paid(CostAction::Exile)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
