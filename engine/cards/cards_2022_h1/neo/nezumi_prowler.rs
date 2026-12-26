// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Prowler {1}{B}
//! Artifact Creature — Rat Ninja, 3/1
//!
//! Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! When this creature enters, target creature you control gains deathtouch and lifelink until end
//! of turn.
// End of the generated card header.
// Provisional (unread f1aab641c8cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NezumiProwler
    .abilities(&[
        Ability::ninjutsu(mana("{1}{B}")),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
