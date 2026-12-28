// Generated from the card store by `just card header`: notes go below the end marker.
//! Benediction of Moons {W}
//! Sorcery
//!
//! You gain 1 life for each player.
//! Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target
//! creature.)
//! When the creature this card haunts dies, you gain 1 life for each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static GAIN: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::PlayersWho(Players::EachPlayer, &Condition::All(&[])),
};

pub static CARD: CardDef = Printed::BenedictionOfMoons
    .abilities(&[
        Ability::spell().effect(&GAIN),
        Ability::haunt_spell(),
        Ability::triggered(&Trigger::HAUNTED_CREATURE_DIES)
            .in_zones(ZoneSet::EXILE)
            .effect(&GAIN),
    ])
    .card();
