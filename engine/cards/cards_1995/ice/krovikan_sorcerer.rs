// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Sorcerer {2}{U}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! {T}, Discard a nonblack card: Draw a card.
//! {T}, Discard a black card: Draw two cards, then discard one of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanSorcerer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Not(&Filter::Colors(Colors::BLACK))),
        ]))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Colors(Colors::BLACK)),
        ]))
        .effect(&sequence(&[
            draw(you(), 2),
            choose(you(), those(), Prompt::new(Purpose::Discard).most(1)),
            discard_cards(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Only the two cards drawn can be discarded")
            .battlefield(P0, &[Card::KrovikanSorcerer])
            .hand(P0, &[Card::Swamp, Prop::FlashCreature])
            .library(P0, &[Card::Island, Card::Forest, Card::Mountain])
            .actions(&[
                ME.activates(Card::KrovikanSorcerer, 1),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Card::Forest),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ])];
}
