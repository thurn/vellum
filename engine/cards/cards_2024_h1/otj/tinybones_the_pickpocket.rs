// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones, the Pickpocket {B}
//! Legendary Creature — Skeleton Rogue, 1/1
//!
//! Deathtouch
//! Whenever Tinybones deals combat damage to a player, you may cast target nonland permanent card
//! from that player's graveyard, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinybonesThePickpocket
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    nonland(),
                ]))
                .that_player_controls(),
            )
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.any_mana() },
            )),
    ])
    .card();
