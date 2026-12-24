// Generated from the card store by `just card header`: notes go below the end marker.
//! Maraleaf Rider {1}{G}
//! Creature — Elf Knight, 3/1
//!
//! Sacrifice a Food: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (unread 502e2cfee62b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraleafRider
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))]))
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
        )),
    ])
    .card();
