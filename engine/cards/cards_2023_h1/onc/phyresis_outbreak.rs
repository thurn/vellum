// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyresis Outbreak {2}{B}
//! Sorcery
//!
//! Each opponent gets a poison counter. Then each creature your opponents control gets -1/-1 until
//! end of turn for each poison counter its controller has.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const POISON: Amount = Amount::PlayerCounters(Players::ThatPlayer, CounterKind::Poison);

pub static CARD: CardDef = Printed::PhyresisOutbreak
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_player_counters(each_opponent(), CounterKind::Poison, 1),
        // Each opponent's creatures get as many as that opponent has.
        for_each_player(
            each_opponent(),
            &modify(
                permanents_controlled_by(&Players::ThatPlayer, creature()),
                &[Modification::minus_pt_by(&POISON, &POISON)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OUTBREAK: &str = Card::PhyresisOutbreak;
    const BEARS: &str = Prop::GreenCreature;

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        // P1 gets a first counter and P2 a second, so only P2's 2/2 dies.
        Scenario::new("Phyresis Outbreak shrinks each creature by its controller's poison")
            .seats(3)
            .player_counters(P2, &[poison(1)])
            .hand(P0, &[OUTBREAK])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, BEARS])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[BEARS])
            .actions(&[
                ME.casts(OUTBREAK),
                Resolve,
                ME.pt(BEARS, 2, 2),
                THEM.player_counters(CounterKind::Poison, 1),
                THEM.pt(BEARS, 1, 1),
                Player(P2).player_counters(CounterKind::Poison, 2),
                Player(P2).controls(BEARS, 0),
            ]),
    ];
}
