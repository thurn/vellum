// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Scrabbler {3}{B}
//! Creature — Zombie, 2/2
//!
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
//! When this creature enters, if its madness cost was paid, you may return target creature card
//! from a graveyard to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveScrabbler
    .abilities(&[
        Ability::madness(),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Madness))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
