// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanguard of the Rose {1}{W}
//! Creature — Vampire Knight, 3/1
//!
//! {1}, Sacrifice another creature or artifact: This creature gains indestructible until end of
//! turn. Tap it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VanguardOfTheRose
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
        ]))],
    ))
    .effect(&sequence(&[
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        Effect::Tap(this()),
    ]))])
    .card();
