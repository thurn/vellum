// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Response {1}{U}
//! Instant
//!
//! Counter target spell or ability an opponent controls that targets a land you control. If a
//! permanent's ability is countered this way, destroy that permanent.
//! Draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Recipients = Recipients::Permanents(permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::TeferisResponse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::All(&[
                Filter::Whose(&Players::EachOpponent),
                Filter::Targets {
                    what: &YOUR_LANDS,
                    only: false,
                },
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            destroy(Objects::CounteredSources),
            draw(you(), 2),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Teferi's Response counters a Port's ability and destroys the Port")
            .interaction(&[Card::RishadanPort])
            .battlefield(P0, &[Card::Forest, Card::Island, Card::Island])
            .hand(P0, &[Card::TeferisResponse])
            .library(P0, &[Card::Plains, Card::Forest])
            .battlefield(P1, &[Card::RishadanPort, Card::Island])
            .actions(&[
                THEM.activates(Card::RishadanPort, 1),
                THEM.targets(Card::Forest),
                ME.casts(Card::TeferisResponse),
                Resolve,
                THEM.has(Zone::Graveyard, Card::RishadanPort, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("Teferi's Response counters a Boomerang aimed at a land")
            .interaction(&[Card::Boomerang])
            .battlefield(P0, &[Card::Forest, Card::Island, Card::Island])
            .hand(P0, &[Card::TeferisResponse])
            .library(P0, &[Card::Plains, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Card::Boomerang])
            .actions(&[
                THEM.casts(Card::Boomerang),
                THEM.targets(Card::Forest),
                ME.casts(Card::TeferisResponse),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Boomerang, 1),
                ME.controls(Card::Forest, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
