// Generated from the card store by `just card header`: notes go below the end marker.
//! Sower of Discord {4}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! As this creature enters, choose two players.
//! Whenever damage is dealt to one of the chosen players, the other chosen player also loses that
//! much life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SowerOfDiscord
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoPlayers)),
        Ability::triggered(&Trigger::player_dealt_damage(Players::OneOfChosen, false)).effect(
            &Effect::LoseLife {
                player: Players::OtherChosen,
                amount: Amount::Carried,
            },
        ),
    ])
    .card();
