// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorb Identity {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. You may have Shapeshifters you control become copies
//! of that creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsorbIdentity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Sequence(&[
            return_to_hand(target()),
            may(
                you(),
                &become_copy(
                    permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Shapeshifter),
                        yours(),
                    ])),
                    target(),
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ABSORB: &str = Card::AbsorbIdentity;
    const GIANT: &str = Card::HillGiant;
    const SHIFTER: &str = Card::WoodlandChangeling;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 608.2h: the creature is copied as it last existed on the battlefield.
        Scenario::new("a Shapeshifter becomes a copy of the creature just returned")
            .interaction(&[GIANT, SHIFTER])
            .hand(P0, &[ABSORB])
            .battlefield(P0, &[Card::Island, Card::Island, SHIFTER])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(ABSORB),
                ME.targets(GIANT),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Hand, GIANT, 1),
                ME.controls(GIANT, 1),
                ME.pt(GIANT, 3, 3),
            ]),
        Scenario::new("declining leaves the Shapeshifters as they were")
            .interaction(&[GIANT, SHIFTER])
            .hand(P0, &[ABSORB])
            .battlefield(P0, &[Card::Island, Card::Island, SHIFTER])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(ABSORB),
                ME.targets(GIANT),
                Resolve,
                ME.no(),
                THEM.has(Zone::Hand, GIANT, 1),
                ME.controls(SHIFTER, 1),
            ]),
    ];
}
