// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern of the Lost {1}
//! Artifact
//!
//! When this artifact enters, exile target card from a graveyard.
//! {1}, {T}, Exile this artifact: Exile all cards from all graveyards, then draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LanternOfTheLost
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .effect(&sequence(&[
            exile(cards_in(Zone::Graveyard, &Players::EachPlayer, Filter::Any)),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
