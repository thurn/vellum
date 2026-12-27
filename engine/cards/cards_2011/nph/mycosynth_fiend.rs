// Generated from the card store by `just card header`: notes go below the end marker.
//! Mycosynth Fiend {2}{G}
//! Creature — Phyrexian Horror, 2/2
//!
//! This creature gets +1/+1 for each poison counter your opponents have.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each poison counter your opponents have".
const POISON: Amount = Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison);

pub static CARD: CardDef = Printed::MycosynthFiend
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&POISON, &POISON)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIEND: &str = Card::MycosynthFiend;
    const INFECTOR: &str = Card::GlistenerElf;

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "the creature counts its opponent's poison counters and not its controller's",
        )
        .battlefield(P0, &[FIEND])
        .player_counters(P0, &[poison(1)])
        .player_counters(P1, &[poison(3)])
        .actions(&[ME.pt(FIEND, 5, 5)]),
        Scenario::new("the creature counts the poison counters of every opponent together")
            .seats(3)
            .battlefield(P0, &[FIEND])
            .player_counters(P1, &[poison(2)])
            .player_counters(P2, &[poison(1)])
            .actions(&[ME.pt(FIEND, 5, 5)]),
        Scenario::new("the creature grows once the combat damage it is dealt beside gives poison")
            .interaction(&[INFECTOR])
            .battlefield(P0, &[FIEND, INFECTOR])
            .actions(&[
                ME.pt(FIEND, 2, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FIEND),
                ME.attacks_with(INFECTOR),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                THEM.player_counters(CounterKind::Poison, 1),
                ME.pt(FIEND, 3, 3),
            ]),
    ];
}
