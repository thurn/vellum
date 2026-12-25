// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquatic Alchemist {1}{U}
//! Creature — Elemental, 1/3
//!
//! Whenever you cast your first instant or sorcery spell each turn, this creature gets +2/+0 until
//! end of turn.
//!
//! Bubble Up {2}{U}
//! Sorcery — Adventure
//!
//! Put target instant or sorcery card from your graveyard on top of your library. (Then exile this
//! card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AquaticAlchemist,
    PrintedShape::AquaticAlchemist,
    &[
        Printed::AquaticAlchemist.abilities(&[Ability::triggered(
            &Trigger::casts(Players::You, instant_or_sorcery())
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))]),
        Printed::BubbleUp.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[instant_or_sorcery(), yours()]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
