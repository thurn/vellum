// Generated from the card store by `just card header`: notes go below the end marker.
//! The Odd Acorn Gang {3}{B}{G}
//! Legendary Creature — Squirrel Warrior, 5/5
//!
//! Reach, menace, trample
//! Squirrels you control have "{T}: Target Squirrel gets +2/+2 and gains trample until end of turn.
//! Activate only as a sorcery."
//! Whenever one or more Squirrels you control deal combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 7ceb15d6fed1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Subtype(Subtype::Squirrel),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::TheOddAcornGang
    .keywords(
        Keywords::MENACE
            .union(Keywords::REACH)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Squirrel),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Squirrel),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
