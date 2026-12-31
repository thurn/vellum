// Generated from the card store by `just card header`: notes go below the end marker.
//! Maddening Wind {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to
//! that player.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaddeningWind
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{G}"))),
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();
