// Generated from the card store by `just card header`: notes go below the end marker.
//! Firesong and Sunspeaker {4}{R}{W}
//! Legendary Creature — Minotaur Cleric, 4/6
//!
//! Red instant and sorcery spells you control have lifelink.
//! Whenever a white instant or sorcery spell causes you to gain life, Firesong and Sunspeaker deals
//! 3 damage to target creature or player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiresongAndSunspeaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                instant_or_sorcery(),
                yours(),
                Filter::Colors(Colors::RED),
                Filter::InZone(Zone::Stack),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::triggered(&Trigger::gains_life_from_spell(
            Players::You,
            &Filter::All(&[Filter::Colors(Colors::WHITE), instant_or_sorcery()]),
        ))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
