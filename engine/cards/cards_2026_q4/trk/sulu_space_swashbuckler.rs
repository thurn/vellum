// Generated from the card store by `just card header`: notes go below the end marker.
//! Sulu, Space Swashbuckler {1}{W}
//! Legendary Creature — Human Pilot, 2/2
//!
//! First strike
//! Whenever Sulu becomes tapped, if an Equipment or Spacecraft entered the battlefield under your
//! control this turn, draw a card.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuluSpaceSwashbuckler
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Subtype(Subtype::Spacecraft),
                ])),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SULU: &str = Card::SuluSpaceSwashbuckler;
    const EQUIPMENT: &str = Prop::Equipment;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("attacking after an Equipment entered draws a card")
                .battlefield(P0, &[SULU, Card::Plains])
                .hand(P0, &[EQUIPMENT])
                .actions(&[
                    ME.casts(EQUIPMENT),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(SULU),
                    advance_to(1, TurnStep::DeclareAttackers),
                    Resolve,
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
