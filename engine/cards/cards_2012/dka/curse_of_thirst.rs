// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Thirst {4}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, this Aura deals damage to that player equal to
//! the number of Curses attached to them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CURSES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Curse),
    Filter::AttachedToPlayer(&Players::Enchanted),
]));

pub static CARD: CardDef = Printed::CurseOfThirst
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
            &Effect::DealDamage {
                to: Recipients::Players(Players::Enchanted),
                amount: Amount::Count(&THEIR_CURSES),
            },
        ),
    ])
    .card();
