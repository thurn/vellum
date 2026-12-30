// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellie, Brick Master {1}{R}
//! Legendary Creature — Human Survivor, 2/1
//!
//! Distract the Horde — Whenever a player attacks one of your opponents, that attacking player
//! creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's
//! attacking that opponent.
//! Partner—Survivors (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Attacking;

static INFECTED: CardDef = Token::CordycepsInfected.card();

pub static CARD: CardDef = Printed::EllieBrickMaster
    .abilities(&[
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) }).effect(
            &create_tokens_arriving(
                ATTACKING_PLAYER,
                &INFECTED,
                Amount::Fixed(1),
                Arrival {
                    tapped: true,
                    attacking: Some(Attacking::ThatPlayer),
                    ..Arrival::NONE
                },
            ),
        ),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors")),
    ])
    .flavor_words(&[FlavorWord::new(0, "Distract the Horde")])
    .card()
    .creating(&[&INFECTED]);
