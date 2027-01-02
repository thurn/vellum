// Generated from the card store by `just card header`: notes go below the end marker.
//! Confounding Conundrum {1}{U}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! Whenever a land an opponent controls enters, if that player had another land enter the
//! battlefield under their control this turn, they return a land they control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Span, Subject, Tally, TriggerEvent};

const THEIR_LAND: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(land())).whose(Players::EachOpponent);

/// The player who controlled the entering land as it entered.
const THAT_PLAYER: Players = Players::ThatPlayer;

pub static CARD: CardDef = Printed::ConfoundingConundrum
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::triggered(&THEIR_LAND)
            .only_if(&Condition::Compare(
                Amount::Tally(THAT_PLAYER, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&sequence(&[
                choose(
                    THAT_PLAYER,
                    cards_in(Zone::Battlefield, &THAT_PLAYER, land()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONUNDRUM: &str = Card::ConfoundingConundrum;
    const AZUSA: &str = Card::AzusaLostButSeeking;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The second land of a turn makes its controller return a land they choose",
    )
    .interaction(&[Card::AzusaLostButSeeking])
    .battlefield(P0, &[AZUSA, Card::Mountain])
    .battlefield(P1, &[CONUNDRUM])
    .hand(P0, &[Card::Forest, Card::Forest])
    .actions(&[
        ME.plays(Card::Forest),
        ME.has(Zone::Battlefield, Card::Forest, 1),
        ME.plays(Card::Forest),
        Resolve,
        ME.picks(Card::Mountain),
        ME.has(Zone::Hand, Card::Mountain, 1),
        ME.controls(Card::Forest, 2),
    ])];
}
