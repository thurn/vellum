// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden-Tail Trainer {1}{G}{W}
//! Creature — Fox Samurai, 1/3
//!
//! Aura and Equipment spells you cast cost {X} less to cast, where X is this creature's power.
//! Whenever this creature attacks, other modified creatures you control get +X/+X until end of
//! turn, where X is this creature's power. (Equipment, Auras you control, and counters are
//! modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ITS_POWER: Amount = Amount::Power(this());
const OTHER_MODIFIED: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::Modified,
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::GoldenTailTrainer
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Subtype(Subtype::Equipment),
            ]),
            SpellCost::LessBy(&ITS_POWER),
        )),
        whenever_attacks(&modify(
            OTHER_MODIFIED,
            &[Modification::plus_pt_by(&ITS_POWER, &ITS_POWER)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
