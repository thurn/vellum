// Generated from the card store by `just card header`: notes go below the end marker.
//! Myth Unbound {2}{G}
//! Enchantment
//!
//! Your commander costs {1} less to cast for each time it's been cast from the command zone this
//! game.
//! Whenever your commander is put into the command zone from anywhere, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythUnbound
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::YOUR_COMMANDER_CARD,
            SpellCost::LessByItsOwn(&Amount::CastsOfCommander(this())),
        )),
        Ability::triggered(&Trigger::put_into_command_zone(Filter::YOUR_COMMANDER_CARD))
            .effect(&draw(you(), 1)),
    ])
    .card();
