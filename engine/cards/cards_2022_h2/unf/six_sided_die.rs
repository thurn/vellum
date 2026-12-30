// Generated from the card store by `just card header`: notes go below the end marker.
//! Six-Sided Die {2}{B}
//! Instant
//!
//! Choose target creature. Roll a six-sided die.
//! 1 — It has base toughness 1 until end of turn.
//! 2 — Put two -1/-1 counters on it.
//! 3 — Six-Sided Die deals 3 damage to it and you gain 3 life.
//! 4 — It gets -4/-4 until end of turn.
//! 5 — Destroy it.
//! 6 — Exile it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SixSidedDie
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::roll_d(
            6,
            &[
                row(
                    1,
                    1,
                    &[modify(
                        target(),
                        &[Modification::SetBaseToughness(&Amount::Fixed(1))],
                        Duration::EndOfTurn,
                    )],
                ),
                row(2, 2, &[add_counters(target(), CounterKind::MinusOne, 2)]),
                row(
                    3,
                    3,
                    &[
                        Effect::DealDamage {
                            to: Recipients::Permanents(target()),
                            amount: Amount::Fixed(3),
                        },
                        gain_life(you(), 3),
                    ],
                ),
                row(
                    4,
                    4,
                    &[modify(
                        target(),
                        &[Modification::ModifyPt(-4, -4)],
                        Duration::EndOfTurn,
                    )],
                ),
                row(5, 5, &[destroy(target())]),
                row(6, 6, &[exile(target())]),
            ],
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Six-Sided Die: a 1 sets base toughness to 1")
            .rolls(&[1])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[Card::SixSidedDie])
            .actions(&[ME.casts(Card::SixSidedDie), Resolve, THEM.pt(BEARS, 2, 1)]),
        Scenario::new("Six-Sided Die: a 3 deals 3 damage and you gain 3 life")
            .rolls(&[3])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[Card::SixSidedDie])
            .actions(&[
                ME.casts(Card::SixSidedDie),
                Resolve,
                ME.life(23),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
