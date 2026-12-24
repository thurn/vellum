// Generated from the card store by `just card header`: notes go below the end marker.
//! Azra Smokeshaper {3}{B}
//! Creature — Azra Ninja, 3/3
//!
//! Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! When this creature enters, target creature you control gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 075623426b36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzraSmokeshaper
    .abilities(&[
        Ability::ninjutsu(mana("{1}{B}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
