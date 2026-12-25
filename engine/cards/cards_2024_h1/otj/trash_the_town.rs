// Generated from the card store by `just card header`: notes go below the end marker.
//! Trash the Town {G}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Put two +1/+1 counters on target creature.
//! + {1} — Target creature gains trample until end of turn.
//! + {1} — Until end of turn, target creature gains "Whenever this creature deals combat damage to
//!   a player, draw two cards."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrashTheTown
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::creature()],
        )
        .costed(mana("{2}"), None),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            &[TargetSpec::creature()],
        )
        .costed(mana("{1}"), None),
    ]))])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 2)),
    ])
    .card();
