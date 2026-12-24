// Generated from the card store by `just card header`: notes go below the end marker.
//! The Earth King {3}{G}
//! Legendary Creature — Human Noble Ally, 2/2
//!
//! When The Earth King enters, create a 4/4 green Bear creature token.
//! Whenever one or more creatures you control with power 4 or greater attack, search your library
//! for up to that many basic land cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Earth King
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::TheEarthKing
    .abilities(&[
        when_enters(&create_tokens(you(), &BEAR, 1)),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[creature(), power_at_least(4)]),
            Declared::ANY,
        ))
        .effect(&Effect::Search {
            player: you(),
            filter: Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
            count: carried(),
            found: Found::OntoBattlefieldTapped,
        }),
    ])
    .card()
    .creating(&[&BEAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Earth King's Bear attacks and searches up one basic land")
                .hand(P0, &[Card::TheEarthKing])
                .battlefield(
                    P0,
                    &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
                )
                .library(P0, &[Card::Island, Card::Plains, Card::Mountain])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::TheEarthKing),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with("Bear Token"),
                    ME.done_attacking(),
                    ME.picks_up_to(Card::Plains),
                    advance_to(3, TurnStep::PostcombatMain),
                    ME.controls(Card::Plains, 1),
                    THEM.life(16),
                ]),
        ];
}
