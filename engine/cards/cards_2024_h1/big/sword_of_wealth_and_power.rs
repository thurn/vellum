// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Wealth and Power {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from instants and from sorceries.
//! Whenever equipped creature deals combat damage to a player, create a Treasure token. When you
//! next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for
//! the copy.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Protection, Subject};

pub static CARD: CardDef = Printed::SwordOfWealthAndPower
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::From(&Filter::Types(Types::INSTANT))),
                Modification::AddProtection(Protection::From(&Filter::Types(Types::SORCERY))),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[create_tokens(you(), &TREASURE, 1), delay(3)])),
        Ability::equip(mana("{2}")),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card()
    .creating(&[&TREASURE]);
