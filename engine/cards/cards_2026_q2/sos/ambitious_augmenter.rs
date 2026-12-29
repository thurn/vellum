// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambitious Augmenter {G}
//! Creature — Turtle Wizard, 1/1
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! When this creature dies, if it had one or more counters on it, create a 0/0 green and blue
//! Fractal creature token, then put this creature's counters on that token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Ambitious Augmenter
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::AmbitiousAugmenter
    .abilities(&[
        Ability::increment(),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .effect(&sequence(&[
                create_tokens(you(), &FRACTAL, 1),
                put_counters_of(Objects::TriggeredOn, those()),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUGMENTER: &str = "Ambitious Augmenter";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ambitious Augmenter's Fractal gets every kind of counter it had")
                .interaction(&["Murder"])
                .permanents(
                    P0,
                    &[Permanent::new(AUGMENTER).counters(CounterKind::Stun, 1)],
                )
                .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .hand(P0, &["Murder"])
                .actions(&[
                    ME.casts("Murder"),
                    Resolve,
                    ME.pt(AUGMENTER, 2, 2),
                    Resolve,
                    ME.controls(AUGMENTER, 0),
                    Resolve,
                    ME.counters("Fractal Token", CounterKind::PlusOne, 1),
                    ME.counters("Fractal Token", CounterKind::Stun, 1),
                ]),
        ];
}
