// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Covenant {1}{B}{R}
//! Instant
//!
//! As an additional cost to cast this spell, pay X life.
//! Fire Covenant deals X damage divided as you choose among any number of target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireCovenant
    .additional_cost(&[CostPart::LifeX])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&deal_x_divided())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COVENANT: &str = Card::FireCovenant;
    const BEARS: &str = Card::GrizzlyBears;
    const PIKER: &str = Card::GoblinPiker;
    const UNSUMMON: &str = Card::Unsummon;
    const LANDS: &[&str] = &[Card::Plains, Card::Swamp, Card::Mountain];

    const fn share(n: u64) -> Action {
        ME.answers(DecisionKind::ChooseObject, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("divide three as one and two then lose one target")
            .interaction(&[PIKER, UNSUMMON])
            .hand(P0, &[COVENANT])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS, PIKER, Card::Island])
            .hand(P1, &[UNSUMMON])
            .actions(&[
                ME.casts(COVENANT),
                ME.x(3),
                ME.target_count(2),
                ME.targets(BEARS),
                share(1),
                THEM.casts(UNSUMMON),
                THEM.targets(BEARS),
                Resolve,
                ME.life(17),
                THEM.has(Zone::Hand, BEARS, 1),
                THEM.has(Zone::Graveyard, PIKER, 1),
            ]),
        Scenario::new("x zero chooses no targets and pays no life")
            .hand(P0, &[COVENANT])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(COVENANT),
                ME.x(0),
                Resolve,
                ME.life(20),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
