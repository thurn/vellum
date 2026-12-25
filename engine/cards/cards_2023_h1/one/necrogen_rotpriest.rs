// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Rotpriest {2}{B}{G}
//! Creature — Phyrexian Zombie Cleric, 1/5
//!
//! Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
//! Whenever a creature you control with toxic deals combat damage to a player, that player gets an
//! additional poison counter.
//! {1}{B}{G}: Target creature you control with toxic gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NecrogenRotpriest
    .abilities(&[
        Ability::toxic(2),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[creature(), yours(), Filter::WithToxic])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_player_counters(that_player(), CounterKind::Poison, 1)),
        Ability::activated(Cost::mana(mana("{1}{B}{G}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                yours(),
                Filter::WithToxic,
            ])))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
