// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiform Wonder {5}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Pay {E}: This creature gains your choice of flying, vigilance, or lifelink until end of turn.
//! Pay {E}: This creature gets +2/-2 or -2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultiformWonder
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .effect(&modify_by_choice(
            this(),
            &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            1,
        )]))
        .effect(&one_of(&[
            modify(
                this(),
                &[Modification::ModifyPt(2, -2)],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::ModifyPt(-2, 2)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
