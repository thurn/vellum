// Generated from the card store by `just card header`: notes go below the end marker.
//! Tersa Lightshatter {2}{R}
//! Legendary Creature — Orc Wizard, 3/3
//!
//! Haste
//! When Tersa Lightshatter enters, discard up to two cards, then draw that many cards.
//! Whenever Tersa Lightshatter attacks, if there are seven or more cards in your graveyard, exile a
//! card at random from your graveyard. You may play that card this turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TersaLightshatter
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        whenever_attacks(&sequence(&[
            choose_at_random(graveyard_of(&Players::You)),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TERSA: &str = Card::TersaLightshatter;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Tersa Lightshatter attacking with seven cards in the graveyard exiles one of them",
    )
    .battlefield(P0, &[TERSA])
    .graveyard(P0, &[Card::Mountain; 7])
    .actions(&[
        ME.attacks_with(TERSA),
        Resolve,
        ME.has(Zone::Exile, Card::Mountain, 1),
        ME.has(Zone::Graveyard, Card::Mountain, 6),
    ])];
}
