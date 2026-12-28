// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Seer {4}{U}
//! Creature — Moonfolk Wizard, 2/3
//!
//! Flying
//! {4}, Return two lands you control to their owner's hand: Discard all the cards in your hand,
//! then draw that many cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiSeer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: land(),
                other: false,
                measure: Measure::Count(2),
            },
        )],
    ))
        .effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card();
