// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Delver {3}{B}{B}
//! Creature — Phyrexian Zombie, 3/2
//!
//! When this creature enters, return target creature card from your graveyard to the battlefield.
//! You lose life equal to that card's mana value.
// End of the generated card header.
// Provisional (unread 065323090a89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDelver
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
