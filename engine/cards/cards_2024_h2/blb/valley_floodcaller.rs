// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Floodcaller {2}{U}
//! Creature — Otter Wizard, 2/2
//!
//! Flash
//! You may cast noncreature spells as though they had flash.
//! Whenever you cast a noncreature spell, Birds, Frogs, Otters, and Rats you control get +1/+1
//! until end of turn. Untap them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const KIN: Filter = Filter::All(&[
    yours(),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Bird),
        Filter::Subtype(Subtype::Frog),
        Filter::Subtype(Subtype::Otter),
        Filter::Subtype(Subtype::Rat),
    ]),
]);

pub static CARD: CardDef = Printed::ValleyFloodcaller
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(noncreature()),
            when: When::AsInstant,
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            modify(
                permanents(KIN),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(permanents(KIN)),
        ])),
    ])
    .card();
