// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Birthing {2}{B}
//! Instant
//!
//! Devoid (This card has no color.)
//! Target opponent exiles a card from their graveyard. You create a 1/1 colorless Eldrazi Scion
//! creature token. It has "Sacrifice this token: Add {C}."
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::GraveBirthing
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                cards_in(Zone::Graveyard, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            create_tokens(you(), &ELDRAZI_SCION, 1),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).says_you_at(&[0])])
    .card()
    .creating(&[&ELDRAZI_SCION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An empty graveyard still leaves the token and the card")
                .battlefield(P0, &[Card::Swamp; 3])
                .hand(P0, &[Card::GraveBirthing])
                .library(P0, &[Card::Island; 4])
                .library(P1, &[Card::Island; 4])
                .actions(&[
                    ME.casts(Card::GraveBirthing),
                    Resolve,
                    ME.controls("Eldrazi Scion Token", 1),
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
