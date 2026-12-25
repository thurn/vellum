// Generated from the card store by `just card header`: notes go below the end marker.
//! Oboro Envoy {3}{U}
//! Creature — Moonfolk Wizard, 1/3
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Target creature gets -X/-0 until end of
//! turn, where X is the number of cards in your hand.
// End of the generated card header.
// Provisional (unread d43eda013538, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OboroEnvoy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .where_x()
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::pt_by(
            &Amount::Count(&hand_of(&Players::You)),
            &Amount::Fixed(0),
            PtSigns::MinusPlus,
        )],
        Duration::EndOfTurn,
    ))])
    .card();
