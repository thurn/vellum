// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystifying Maze
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Exile target attacking creature an opponent controls. At the beginning of the next end
//! step, return it to the battlefield tapped under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::MystifyingMaze
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(carried_object())
            }),
        ),
    ])
    .card();
