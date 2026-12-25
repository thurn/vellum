// Generated from the card store by `just card header`: notes go below the end marker.
//! Warg Rider {4}{B}
//! Creature — Orc Warrior, 4/3
//!
//! Menace
//! Other Orcs and Goblins you control have menace.
//! At the beginning of combat on your turn, amass Orcs 2. (Put two +1/+1 counters on an Army you
//! control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature
//! token first.)
// End of the generated card header.
// Provisional (unread 4b070baa63d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WargRider
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Orc),
                    Filter::Subtype(Subtype::Goblin),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&amass(crate::tokens::ORCS, 2)),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
