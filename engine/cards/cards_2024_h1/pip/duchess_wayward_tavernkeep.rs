// Generated from the card store by `just card header`: notes go below the end marker.
//! Duchess, Wayward Tavernkeep {3}{R}
//! Legendary Creature — Human Citizen, 4/3
//!
//! Hunters for Hire — Whenever a creature you control deals combat damage to a player, put a quest
//! counter on it.
//! {1}, Remove a quest counter from a permanent you control: Create a Junk token. (It's an artifact
//! with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this
//! turn. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 7b534f30cdee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::DuchessWaywardTavernkeep
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(that_card(), CounterKind::Quest, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_counter_from(
                CounterKind::Quest,
                Filter::Any,
            )],
        ))
        .effect(&create_tokens(you(), &JUNK, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Hunters for Hire")])
    .card()
    .creating(&[&JUNK]);
