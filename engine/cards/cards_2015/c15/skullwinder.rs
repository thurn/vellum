// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullwinder {2}{G}
//! Creature — Snake, 1/3
//!
//! Deathtouch
//! When this creature enters, return target card from your graveyard to your hand, then choose an
//! opponent. That player returns a card from their graveyard to their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skullwinder
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            choose_value(you(), ChosenKind::Opponent),
            choose(
                Players::Chosen,
                cards_in(Zone::Graveyard, &Players::Chosen, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKULLWINDER: &str = Card::Skullwinder;

    pub const SCENARIOS: &[Scenario] = &[
        // The chosen opponent has nothing to return, and nothing else happens.
        Scenario::new("Skullwinder chooses an opponent with an empty graveyard")
            .seats(3)
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[SKULLWINDER])
            .graveyard(P0, &[Card::GrizzlyBears])
            .graveyard(P1, &[Card::HillGiant])
            .actions(&[
                ME.casts(SKULLWINDER),
                Resolve,
                Resolve,
                ME.chooses_player(Player(P2)),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                Player(P1).has(Zone::Graveyard, Card::HillGiant, 1),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
    ];
}
