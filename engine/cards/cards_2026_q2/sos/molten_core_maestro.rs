// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten-Core Maestro {1}{R}
//! Creature — Goblin Bard, 2/2
//!
//! Menace
//! Opus — Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. If
//! five or more mana was spent to cast that spell, add an amount of {R} equal to this creature's
//! power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenCoreMaestro
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                add_counters(this(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::Compare(
                        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ),
                    &add_mana_of_kind(you(), ManaColor::Red, Amount::Power(Objects::This)),
                ),
            ],
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAESTRO: &str = Card::MoltenCoreMaestro;
    const AXE: &str = Card::LavaAxe;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Molten-Core Maestro adds red for its power after the counter")
                .interaction(&[AXE])
                .battlefield(
                    P0,
                    &[MAESTRO, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
                )
                .hand(P0, &[AXE])
                .actions(&[
                    ME.casts(AXE),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.counters(MAESTRO, CounterKind::PlusOne, 1),
                    ME.mana(ManaColor::Red, 3),
                    Resolve,
                    THEM.life(15),
                ]),
        ];
}
