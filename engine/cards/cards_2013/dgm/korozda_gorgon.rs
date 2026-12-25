// Generated from the card store by `just card header`: notes go below the end marker.
//! Korozda Gorgon {3}{B}{G}
//! Creature — Gorgon, 2/5
//!
//! Deathtouch
//! {2}, Remove a +1/+1 counter from a creature you control: Target creature gets -1/-1 until end of
//! turn.
// End of the generated card header.
// Provisional (unread bc2eca69dab9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorozdaGorgon
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::remove_counter_from(
            CounterKind::PlusOne,
            Filter::Types(Types::CREATURE),
        )],
    ))
    .target(&TargetSpec::creature())
    .effect(&modify(
        target(),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .card();
