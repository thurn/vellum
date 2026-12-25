// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapacious Guest {2}{B}
//! Creature — Halfling Citizen, 2/2
//!
//! Menace
//! Whenever one or more creatures you control deal combat damage to a player, create a Food token.
//! Whenever you sacrifice a Food, put a +1/+1 counter on this creature.
//! When this creature leaves the battlefield, target opponent loses life equal to its power.
// End of the generated card header.
// Provisional (unread 64e0d9578e18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = Printed::RapaciousGuest
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Food)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&FOOD]);
