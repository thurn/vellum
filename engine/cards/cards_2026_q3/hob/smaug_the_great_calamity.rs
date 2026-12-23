// Generated from the card store by `just card header`: notes go below the end marker.
//! Smaug, the Great Calamity {5}{R}{R}
//! Legendary Creature — Dragon, 5/5
//!
//! Flying
//!
//! Spew Flame {4}{R}
//! Sorcery — Adventure
//!
//! Spew Flame deals 5 damage to target creature. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft 859bbd8d8f1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SmaugTheGreatCalamity,
    PrintedShape::SmaugTheGreatCalamity,
    &[
        Printed::SmaugTheGreatCalamity.keywords(Keywords::FLYING),
        Printed::SpewFlame.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
        )]),
    ],
);
