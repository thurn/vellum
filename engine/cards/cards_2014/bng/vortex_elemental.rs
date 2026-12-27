// Generated from the card store by `just card header`: notes go below the end marker.
//! Vortex Elemental {U}
//! Creature — Elemental, 0/1
//!
//! {U}: Put this creature and each creature blocking or blocked by it on top of their owners'
//! libraries, then those players shuffle.
//! {3}{U}{U}: Target creature blocks this creature this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIS_AND_COMBAT: Objects = Objects::And(
    &this(),
    &permanents(Filter::All(&[
        creature(),
        Filter::InCombatWith(CombatSide::Either, &this()),
    ])),
);

pub static CARD: CardDef = Printed::VortexElemental
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&sequence(&[
            put_into_library(THIS_AND_COMBAT, LibraryPosition::Top),
            shuffle(Players::OwnerOf(those())),
        ])),
        Ability::activated(Cost::mana(mana("{3}{U}{U}")))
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
