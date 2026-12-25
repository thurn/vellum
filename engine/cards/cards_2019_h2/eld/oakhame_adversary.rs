// Generated from the card store by `just card header`: notes go below the end marker.
//! Oakhame Adversary {3}{G}
//! Creature — Elf Warrior, 2/3
//!
//! This spell costs {2} less to cast if an opponent controls a green permanent.
//! Deathtouch
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 9e205782f3fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OakhameAdversary
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Colors(Colors::GREEN),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
