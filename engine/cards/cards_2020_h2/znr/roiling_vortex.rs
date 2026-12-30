// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Vortex {1}{R}
//! Enchantment
//!
//! At the beginning of each player's upkeep, this enchantment deals 1 damage to them.
//! Whenever a player casts a spell, if no mana was spent to cast that spell, this enchantment deals
//! 5 damage to that player.
//! {R}: Your opponents can't gain life this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilingVortex
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&deal_damage_to(that_player(), 1)),
        Ability::triggered(&Trigger::casts(Players::EachPlayer, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&deal_damage_to(that_player(), 5)),
        Ability::activated(Cost::mana(mana("{R}")))
            .effect(&cant_gain_life(Players::EachOpponent, Duration::EndOfTurn)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
