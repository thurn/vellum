// Generated from the card store by `just card header`: notes go below the end marker.
//! Wail of the Forgotten {U}{B}
//! Sorcery
//!
//! Descend 8 — Choose one. If there are eight or more permanent cards in your graveyard as you cast
//! this spell, choose one or more instead.
//! • Return target nonland permanent to its owner's hand.
//! • Target opponent discards a card.
//! • Look at the top three cards of your library. Put one of them into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DESCEND_8: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::WailOfTheForgotten
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::permanent(nonland())],
            ),
            Mode::new(&discard(target_player(), 1), &[TargetSpec::opponent()]),
            Mode::new(
                &dig_choose(you(), 3, &Choose::into_hand(1), LibraryRest::Graveyard),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: DESCEND_8,
            max: 3,
            optional: true,
        }),
    )])
    .flavor_words(&[FlavorWord::new(0, "Descend 8")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::WailOfTheForgotten;
    const CREATURE: &str = Prop::GreenWhiteCreature;

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .hand(P0, &[SPELL])
        .battlefield(P0, &[Card::Island, Card::Swamp])
        .graveyard(P0, &[Card::Plains; 8])
        .battlefield(P1, &[CREATURE])
        .titled("Wail of the Forgotten may stop at two of its three modes")
        .actions(&[
            ME.casts(SPELL),
            mode(0),
            mode(1),
            ME.answers(DecisionKind::Mode, Pick::Pass),
            Resolve,
            THEM.controls(CREATURE, 0),
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ])];
}
