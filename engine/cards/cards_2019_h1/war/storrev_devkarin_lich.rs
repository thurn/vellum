// Generated from the card store by `just card header`: notes go below the end marker.
//! Storrev, Devkarin Lich {1}{B}{B}{G}
//! Legendary Creature — Zombie Elf Wizard, 5/4
//!
//! Trample
//! Whenever Storrev deals combat damage to a player or planeswalker, return to your hand target
//! creature or planeswalker card in your graveyard that wasn't put there this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StorrevDevkarinLich
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::PutIntoGraveyardThisCombat),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
