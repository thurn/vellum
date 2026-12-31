// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Hole {3}{B}
//! Sorcery
//!
//! Destroy target creature and up to X other target creatures, where X is the number of Attractions
//! you've visited this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Attractions you've visited this turn", counted as the targets are chosen ([CR 601.2c]).
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
static VISITED: Amount = Amount::Tally(Players::You, Tally::AttractionsVisited, Span::ThisTurn);

pub static CARD: CardDef = Printed::BlackHole
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_amount(
                &VISITED,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )
            .distinct(),
        ])
        .effect(&destroy(Objects::And(&target(), &nth_target(1))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOLE: &str = Card::BlackHole;
    const BOOTH: &str = Card::InformationBooth;
    /// Its enters trigger rolls to visit.
    const CUTTER: &str = Card::LineCutter;
    const SHATTER: &str = Card::Shatter;
    /// Exiles two of your permanents and returns them as new objects.
    const FLICKER: &str = Card::GhostlyFlicker;
    const LIBRARY: &[&str] = &[Card::Island, Card::Island, Card::Island, Card::Island];
    const LANDS: [&str; 14] = [
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Swamp,
    ];
    const THEIRS: &[&str] = &[Prop::Vanilla, Prop::Flier, Prop::GreenCreature];

    const fn mine<const N: usize>(extra: [&'static str; N]) -> [&'static str; 16] {
        let mut board = [Card::Swamp; 16];
        let mut i = 0;
        while i < LANDS.len() {
            board[i] = LANDS[i];
            i += 1;
        }
        let mut j = 0;
        while j < N {
            board[i + j] = extra[j];
            j += 1;
        }
        board
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("with no visit it destroys only one creature")
            .battlefield(P0, &LANDS)
            .battlefield(P1, THEIRS)
            .hand(P0, &[HOLE])
            .actions(&[
                ME.casts(HOLE),
                ME.targets(Prop::Vanilla),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("two visits in one roll allow two other creatures, each once")
            .interaction(&[BOOTH, CUTTER])
            .battlefield(P0, &mine([BOOTH, BOOTH]))
            .battlefield(P1, THEIRS)
            .library(P0, LIBRARY)
            .rolls(&[6])
            .hand(P0, &[CUTTER, HOLE])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, BOOTH),
                Resolve,
                Resolve,
                ME.casts(HOLE),
                // Three creatures of theirs and Line Cutter.
                ME.deciding(DecisionKind::Target, 4),
                ME.targets(Prop::Vanilla),
                // None, one or two more, though three are left.
                ME.deciding(DecisionKind::TargetCount, 3),
                ME.target_count(2),
                ME.deciding(DecisionKind::Target, 3),
                ME.targets(Prop::Flier),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.controls(CUTTER, 1),
            ]),
        Scenario::new("visiting one Attraction twice counts it once")
            .interaction(&[BOOTH, CUTTER])
            .battlefield(P0, &mine([BOOTH]))
            .battlefield(P1, THEIRS)
            .library(P0, LIBRARY)
            .rolls(&[6, 6])
            .hand(P0, &[CUTTER, CUTTER, HOLE])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(HOLE),
                ME.targets(Prop::Vanilla),
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.target_count(1),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("an Attraction visited again after a blink counts twice")
            .interaction(&[BOOTH, CUTTER, FLICKER])
            .battlefield(P0, &mine([BOOTH]))
            .battlefield(P1, THEIRS)
            .library(P0, LIBRARY)
            .rolls(&[6, 6])
            .hand(P0, &[CUTTER, FLICKER, HOLE])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(FLICKER),
                ME.targets(BOOTH),
                ME.targets(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(HOLE),
                ME.targets(Prop::Vanilla),
                ME.deciding(DecisionKind::TargetCount, 3),
                ME.target_count(2),
                ME.targets(Prop::Flier),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        Scenario::new("a visited Attraction that has left still counts")
            .interaction(&[BOOTH, CUTTER, SHATTER])
            .battlefield(P0, &mine([BOOTH]))
            .battlefield(P1, THEIRS)
            .library(P0, LIBRARY)
            .rolls(&[6])
            .hand(P0, &[CUTTER, SHATTER, HOLE])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(SHATTER),
                Resolve,
                ME.controls(BOOTH, 0),
                ME.casts(HOLE),
                ME.targets(Prop::Vanilla),
                ME.target_count(1),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        Scenario::new("a later visit adds no target, and the legal target is still destroyed")
            .interaction(&[BOOTH, CUTTER, FLICKER])
            .battlefield(P0, &mine([BOOTH]))
            .battlefield(P1, THEIRS)
            .library(P0, LIBRARY)
            .rolls(&[6, 6])
            .hand(P0, &[CUTTER, FLICKER, HOLE])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(HOLE),
                ME.targets(CUTTER),
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                // Line Cutter becomes a new object, and its roll visits again.
                ME.casts(FLICKER),
                ME.targets(CUTTER),
                ME.targets(Card::Mountain),
                Resolve,
                Resolve,
                Resolve,
                stack(1),
                Resolve,
                ME.controls(CUTTER, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
