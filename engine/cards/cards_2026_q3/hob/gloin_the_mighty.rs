// Generated from the card store by `just card header`: notes go below the end marker.
//! Glóin the Mighty {3}{R}
//! Legendary Creature — Dwarf Warrior, 4/3
//!
//! At the beginning of your first main phase, add {R}{R}.
//!
//! Easy Pickings {2}{R}
//! Sorcery — Adventure
//!
//! Easy Pickings deals 1 damage to each creature your opponents control. (Then exile this card. You
//! may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread b6b60fe9d907, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GloinTheMighty,
    PrintedShape::GloinTheMighty,
    &[
        Printed::GloinTheMighty.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::PrecombatMain,
            Players::You,
        ))
        .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)))]),
        Printed::EasyPickings.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(1),
        })]),
    ],
);
