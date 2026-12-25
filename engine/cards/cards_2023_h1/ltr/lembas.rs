// Generated from the card store by `just card header`: notes go below the end marker.
//! Lembas {2}
//! Artifact — Food
//!
//! When this artifact enters, scry 1, then draw a card.
//! {2}, {T}, Sacrifice this artifact: You gain 3 life.
//! When this artifact is put into a graveyard from the battlefield, its owner shuffles it into
//! their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lembas
    .abilities(&[
        when_enters(&sequence(&[scry(you(), 1), draw(you(), 1)])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&shuffle_into(
            Players::OwnerOf(that_card_from_your_graveyard()),
            that_card_from_your_graveyard(),
        )),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
