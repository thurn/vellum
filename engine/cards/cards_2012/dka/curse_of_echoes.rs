// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Echoes {4}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player casts an instant or sorcery spell, each other player may copy that
//! spell and may choose new targets for the copy they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfEchoes
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::casts(Players::Enchanted, instant_or_sorcery())).effect(
            &for_each_player(
                Players::EachOther(&Players::Enchanted),
                &may(
                    that_player(),
                    &Effect::CopySpell {
                        spells: Objects::TriggeredOn,
                        count: Amount::Fixed(1),
                        except: None,
                        new_targets: true,
                        controller: Players::ThatPlayer,
                    },
                ),
            ),
        ),
    ])
    .card();
