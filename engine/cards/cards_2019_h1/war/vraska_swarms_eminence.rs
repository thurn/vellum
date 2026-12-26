// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Swarm's Eminence {2}{B/G}{B/G}
//! Legendary Planeswalker — Vraska, loyalty 5
//!
//! Whenever a creature you control with deathtouch deals damage to a player or planeswalker, put a
//! +1/+1 counter on that creature.
//! −2: Create a 1/1 black Assassin creature token with deathtouch and "Whenever this token deals
//! damage to a planeswalker, destroy that planeswalker."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vraska, Swarm's Eminence
use vellum_card::{Dealing, DealtTo, Subject};
static ASSASSIN: CardDef = Token::AssassinToken
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::This,
        Dealing::Any,
        DealtTo::Permanent(&const { Filter::Types(Types::PLANESWALKER) }),
    ))
    .effect(&destroy(that_card()))])
    .card();

pub static CARD: CardDef = Printed::VraskaSwarmsEminence
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEATHTOUCH),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Any,
            DealtTo::PlayerOrPlaneswalker,
        ))
        .effect(&add_counters(Objects::TriggeredOn, CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &ASSASSIN, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Planeswalker))])])
    .card()
    .creating(&[&ASSASSIN]);
