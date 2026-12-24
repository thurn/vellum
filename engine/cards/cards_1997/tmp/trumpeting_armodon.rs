// Generated from the card store by `just card header`: notes go below the end marker.
//! Trumpeting Armodon {3}{G}
//! Creature — Elephant, 3/3
//!
//! {1}{G}: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (unread c4da03520a9a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrumpetingArmodon
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
