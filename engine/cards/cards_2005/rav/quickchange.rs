// Generated from the card store by `just card header`: notes go below the end marker.
//! Quickchange {1}{U}
//! Instant
//!
//! Target creature becomes the color or colors of your choice until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quickchange
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseColors),
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Quickchange gives the chosen color only and draws a card")
                .hand(P0, &[Card::Quickchange])
                .battlefield(P0, &[Card::Island, Card::Island])
                .battlefield(P1, &[Prop::GreenCreature])
                .actions(&[
                    ME.casts(Card::Quickchange),
                    Resolve,
                    ME.chooses_color(Colors::RED),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                    THEM.colored(Zone::Battlefield, Prop::GreenCreature, Colors::RED),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
