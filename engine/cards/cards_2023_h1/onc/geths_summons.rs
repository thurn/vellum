// Generated from the card store by `just card header`: notes go below the end marker.
//! Geth's Summons {2}{B}{B}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to the battlefield.
//! Corrupted — For each opponent who has three or more poison counters as you cast this spell, put
//! up to one target creature card from that player's graveyard onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GethsSummons
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), yours()]),
            ),
            TargetSpec::up_to_one(TargetKind::GraveyardCard, creature())
                .for_each_poisoned_opponent(3),
        ])
        .effect(&sequence(&[
            return_to_battlefield(target()),
            put_onto_battlefield(&onto_battlefield_under(nth_target(1), you())),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Corrupted")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONS: &str = Card::GethsSummons;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::Flier;
    const THIRD: &str = Prop::GreenCreature;
    const FOUR_SWAMPS: &[&str] = &[Card::Swamp; 4];

    const fn poison(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Geth's Summons takes a creature from each opponent with three poison")
            .seats(3)
            .player_counters(P1, &[poison(3)])
            .player_counters(P2, &[poison(4)])
            .hand(P0, &[SUMMONS])
            .battlefield(P0, FOUR_SWAMPS)
            .graveyard(P0, &[MINE])
            .graveyard(P1, &[THEIRS])
            .graveyard(P2, &[THIRD])
            .actions(&[
                ME.casts(SUMMONS),
                ME.target_count(1),
                ME.target_count(2),
                ME.targets(THEIRS),
                Resolve,
                ME.controls(MINE, 1),
                ME.controls(THEIRS, 1),
                ME.controls(THIRD, 1),
            ]),
        // P1 has only two poison counters, so their graveyard is not offered.
        Scenario::new("Geth's Summons leaves the graveyard of an opponent with two poison")
            .seats(3)
            .player_counters(P1, &[poison(2)])
            .player_counters(P2, &[poison(3)])
            .hand(P0, &[SUMMONS])
            .battlefield(P0, FOUR_SWAMPS)
            .graveyard(P1, &[THEIRS])
            .graveyard(P2, &[THIRD])
            .actions(&[
                ME.casts(SUMMONS),
                ME.target_count(1),
                Resolve,
                ME.controls(THIRD, 1),
                THEM.has(Zone::Graveyard, THEIRS, 1),
            ]),
    ];
}
