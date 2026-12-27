// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred, Whispering One {5}{B}{B}
//! Legendary Creature — Phyrexian Praetor, 6/6
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! At the beginning of your upkeep, return target creature card from your graveyard to the
//! battlefield.
//! At the beginning of each opponent's upkeep, that player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread c97b0fdbed15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheoldredWhisperingOne
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &sacrifice_chosen(that_player(), Filter::Types(Types::CREATURE), 1),
        ),
    ])
    .card();
