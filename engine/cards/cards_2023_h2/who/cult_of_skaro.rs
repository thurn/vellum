// Generated from the card store by `just card header`: notes go below the end marker.
//! Cult of Skaro {1}{U}{B}{R}
//! Legendary Artifact Creature — Dalek, 4/4
//!
//! Whenever Cult of Skaro attacks, choose one at random —
//! • Thay — Put a +1/+1 counter on each artifact creature you control.
//! • Caan — Draw two cards.
//! • Sec — Create a 3/3 black Dalek artifact creature token with menace.
//! • Jast — Each opponent loses 4 life.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DALEK: CardDef = Token::DalekToken.keywords(Keywords::MENACE).card();

/// A mode with the name printed before it.
const fn named(name: &'static str, effect: &'static Effect) -> Mode {
    Mode::new(effect, &[]).costed(ManaCost::NONE, Some(name))
}

pub static CARD: CardDef = Printed::CultOfSkaro
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).choosing(&Modal::choose_one_at_random(&[
            named(
                "Thay",
                &add_counters(
                    permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        creature(),
                        yours(),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ),
            named("Caan", &draw(you(), 2)),
            named("Sec", &create_tokens(you(), &DALEK, 1)),
            named("Jast", &lose_life(each_opponent(), 4)),
        ])),
    ])
    .card()
    .creating(&[&DALEK]);
