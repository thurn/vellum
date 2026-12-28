// Generated from the card store by `just card header`: notes go below the end marker.
//! Shisato, Whispering Hunter {3}{G}
//! Legendary Creature — Snake Warrior, 2/2
//!
//! At the beginning of your upkeep, sacrifice a Snake.
//! Whenever Shisato deals combat damage to a player, that player skips their next untap step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShisatoWhisperingHunter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Subtype(Subtype::Snake), 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Keyword(
            &KeywordEffect::NextTime(NextTime::SkipUntapStep(that_player())),
        )),
    ])
    .card();
