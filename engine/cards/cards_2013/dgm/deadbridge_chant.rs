// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadbridge Chant {4}{B}{G}
//! Enchantment
//!
//! When this enchantment enters, mill ten cards.
//! At the beginning of your upkeep, choose a card at random in your graveyard. If it's a creature
//! card, put it onto the battlefield. Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadbridgeChant
    .abilities(&[
        when_enters(&mill(you(), 10)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_at_random(cards_in(Zone::Graveyard, &you(), Filter::Any)),
            if_else(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &put_onto_battlefield(&PutOnto {
                    objects: those(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                &return_to_hand(those()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANT: &str = Card::DeadbridgeChant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the only card in your graveyard, a creature card, enters the battlefield")
            .battlefield(P0, &[CHANT])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
        Scenario::new("the only card in your graveyard, a noncreature card, goes to your hand")
            .battlefield(P0, &[CHANT])
            .graveyard(P0, &[Prop::Instant])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 0),
            ]),
    ];
}
