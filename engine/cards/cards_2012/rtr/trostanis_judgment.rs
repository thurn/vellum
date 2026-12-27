// Generated from the card store by `just card header`: notes go below the end marker.
//! Trostani's Judgment {5}{W}
//! Instant
//!
//! Exile target creature, then populate. (Create a token that's a copy of a creature token you
//! control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrostanisJudgment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[exile(target()), populate()]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::TrostanisJudgment;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Trostani's Judgment exiles a creature and then populates")
                .hand(P0, &[CARD_NAME, Card::CallOfTheConclave])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .interaction(&[Card::CallOfTheConclave])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(Card::CallOfTheConclave),
                    Resolve,
                    ME.casts(CARD_NAME),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.controls("Centaur Token", 2),
                ]),
        ];
}
