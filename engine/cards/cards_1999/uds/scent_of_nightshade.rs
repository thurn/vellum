// Generated from the card store by `just card header`: notes go below the end marker.
//! Scent of Nightshade {1}{B}
//! Instant
//!
//! Reveal any number of black cards in your hand. Target creature gets -X/-X until end of turn,
//! where X is the number of cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScentOfNightshade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::MayRevealAnyNumberFromHand {
                filter: Filter::Colors(Colors::BLACK),
            }),
            modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::ThatMany,
                    &Amount::ThatMany,
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scent counts the black cards revealed during resolution")
                .battlefield(P0, &[Card::Swamp; 2])
                .hand(
                    P0,
                    &[
                        Card::ScentOfNightshade,
                        Card::ScentOfNightshade,
                        Card::Island,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .actions(&[
                    ME.casts(Card::ScentOfNightshade),
                    Resolve,
                    ME.picks_up_to(Card::ScentOfNightshade),
                    THEM.pt(Prop::GreenCreature, 1, 1),
                    advance_to(2, TurnStep::Upkeep),
                    THEM.pt(Prop::GreenCreature, 2, 2),
                ]),
        ];
}
