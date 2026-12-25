// Generated from the card store by `just card header`: notes go below the end marker.
//! Wither and Bloom {1}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn.
//! {1}{B}, Exile this card from your graveyard: Put a +1/+1 counter on target creature you control.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherAndBloom
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
