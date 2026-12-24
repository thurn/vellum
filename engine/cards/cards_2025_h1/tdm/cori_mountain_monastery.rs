// Generated from the card store by `just card header`: notes go below the end marker.
//! Cori Mountain Monastery
//! Land
//!
//! This land enters tapped unless you control a Plains or an Island.
//! {T}: Add {R}.
//! {3}{R}, {T}: Exile the top card of your library. Until the end of your next turn, you may play
//! that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoriMountainMonastery
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Subtype(Subtype::Island),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
