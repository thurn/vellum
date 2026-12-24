// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangle Angler {3}{G}
//! Creature — Phyrexian Horror, 1/5
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {G}: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (unread 6f473ca34828, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TangleAngler
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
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
