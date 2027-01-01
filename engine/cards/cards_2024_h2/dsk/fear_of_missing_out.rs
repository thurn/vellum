// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Missing Out {1}{R}
//! Enchantment Creature — Nightmare, 2/3
//!
//! When this creature enters, discard a card, then draw a card.
//! Delirium — Whenever this creature attacks for the first time each turn, if there are four or
//! more card types among cards in your graveyard, untap target creature. After this phase, there is
//! an additional combat phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::FearOfMissingOut
    .abilities(&[
        when_enters(&sequence(&[discard(you(), 1), draw(you(), 1)])),
        whenever_attacks(&sequence(&[
            Effect::Untap(target()),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ]))
        .target(&TargetSpec::creature())
        .first_time_each_turn()
        .only_if(&DELIRIUM),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
