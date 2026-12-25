// Generated from the card store by `just card header`: notes go below the end marker.
//! Skitterskin {3}{B}
//! Creature — Eldrazi Drone, 4/3
//!
//! Devoid (This card has no color.)
//! This creature can't block.
//! {1}{B}: Regenerate this creature. Activate only if you control another colorless creature.
// End of the generated card header.
// Provisional (unread 9ae97ffcd498, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skitterskin
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colorless,
                ])))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&regenerate(this())),
    ])
    .card();
