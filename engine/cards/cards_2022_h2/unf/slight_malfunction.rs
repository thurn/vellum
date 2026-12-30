// Generated from the card store by `just card header`: notes go below the end marker.
//! Slight Malfunction {1}{R}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact.
//! • Roll a six-sided die. When you do, Slight Malfunction deals 1 damage to each of up to X target
//! creatures, where X is the result.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
    ),
    Mode::new(
        &sequence(&[
            Effect::roll_d(6, &[]),
            reflexive_always_carrying(1, &Amount::ThatMany),
        ]),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::SlightMalfunction
    .abilities(&[
        Ability::modal(&MODAL),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature(),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Slight Malfunction rolls, then damages up to that many creatures")
                .interaction(&[ELVES])
                .rolls(&[2])
                .battlefield(P0, &[Card::Mountain; 2])
                .battlefield(P1, &[ELVES, ELVES, ELVES])
                .hand(P0, &[Card::SlightMalfunction])
                .actions(&[
                    ME.casts(Card::SlightMalfunction),
                    Resolve,
                    ME.target_count(2),
                    Resolve,
                    THEM.controls(ELVES, 1),
                    THEM.has(Zone::Graveyard, ELVES, 2),
                ]),
        ];
}
