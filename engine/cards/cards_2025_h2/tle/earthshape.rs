// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshape {2}{W}
//! Instant
//!
//! Earthbend 3. Then each creature you control with power less than or equal to that land's power
//! gains hexproof and indestructible until end of turn. You gain hexproof until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_POWER: Amount = Amount::Power(target());

pub static CARD: CardDef = Printed::Earthshape
    .abilities(&[Ability::spell()
        .target(&earthbend_target())
        .effect(&sequence(&[
            earthbend(target(), Amount::Fixed(3)),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::stat(
                        Stat::Power,
                        Comparison::AtMost,
                        StatValue::Amount(&LAND_POWER),
                    ),
                ])),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Player(PlayerRules::HEXPROOF),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EARTHSHAPE: &str = Card::Earthshape;
    const FOREST: &str = Card::Forest;
    const BIG: &str = Card::HillGiantHerdgorger;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Earthbend three protects creatures with power three or less after counters",
    )
    .interaction(&[Card::DayOfJudgment, BIG])
    .battlefield(
        P0,
        &[
            FOREST,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Prop::Vanilla,
            BIG,
        ],
    )
    .hand(P0, &[EARTHSHAPE, Card::DayOfJudgment])
    .actions(&[
        ME.casts(EARTHSHAPE),
        ME.targets(FOREST),
        Resolve,
        ME.pt(FOREST, 3, 3),
        ME.casts(Card::DayOfJudgment),
        Resolve,
        ME.controls(FOREST, 1),
        ME.controls(Prop::Vanilla, 1),
        ME.controls(BIG, 0),
    ])];
}
