// Generated from the card store by `just card header`: notes go below the end marker.
//! Shifting Loyalties {5}{U}
//! Sorcery
//!
//! Exchange control of two target permanents that share a card type. (Artifact, creature,
//! enchantment, land, and planeswalker are card types.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShiftingLoyalties
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any).sharing(Quality::CardType),
        )
        .effect(&exchange_control(target(), target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIFT: &str = Card::ShiftingLoyalties;
    const THOPTER: &str = Card::Ornithopter;
    const EREBOS: &str = Card::ErebosBleakHearted;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shifting Loyalties trades an artifact creature for an artifact")
            .interaction(&[Card::SolRing])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::SolRing,
                ],
            )
            .hand(P0, &[SHIFT])
            .battlefield(P1, &[THOPTER])
            .actions(&[
                ME.casts(SHIFT),
                ME.targets(Card::SolRing),
                Resolve,
                ME.controls(THOPTER, 1),
                THEM.controls(Card::SolRing, 1),
            ]),
        Scenario::new("Shifting Loyalties trades an artifact creature for a creature")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[SHIFT])
            .battlefield(P1, &[THOPTER])
            .actions(&[
                ME.casts(SHIFT),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(THOPTER, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Shifting Loyalties on two of your own permanents does nothing")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    THOPTER,
                ],
            )
            .hand(P0, &[SHIFT])
            .actions(&[
                ME.casts(SHIFT),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(THOPTER, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("A type lost in response stops the whole exchange")
            .interaction(&[EREBOS, Card::PhyrexianObliterator, Card::Unsummon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[SHIFT])
            .battlefield(P1, &[EREBOS, Card::PhyrexianObliterator, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.casts(SHIFT),
                ME.targets(Prop::Vanilla),
                ME.targets(EREBOS),
                THEM.casts(Card::Unsummon),
                THEM.targets(Card::PhyrexianObliterator),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(EREBOS, 1),
            ]),
    ];
}
