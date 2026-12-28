// Generated from the card store by `just card header`: notes go below the end marker.
//! Jocasta, Automaton Avenger {3}
//! Legendary Artifact Creature — Robot Hero, 2/2
//!
//! Flying
//! Whenever your commander deals combat damage to a player, put a +1/+1 counter on Jocasta.
//! Whenever you attack with your commander, if this card is in your graveyard, you may return it to
//! the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Defenders, Subject};

const YOUR_COMMANDER: Filter = Filter::All(&[Filter::Owned(&Players::You), Filter::Commander]);

pub static CARD: CardDef = Printed::JocastaAutomatonAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(YOUR_COMMANDER),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            YOUR_COMMANDER,
            Declared::at_least(1),
        ))
        .in_graveyard()
        .effect(&may(
            you(),
            &put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        )),
    ])
    .card();
