// Generated from the card store by `just card header`: notes go below the end marker.
//! Phalanx Formation {2}{W}
//! Instant
//!
//! Strive — This spell costs {1}{W} more to cast for each target beyond the first.
//! Any number of target creatures each gain double strike until end of turn. (They deal both
//! first-strike and regular combat damage.)
// End of the generated card header.
// Provisional (unread 217c1265ca13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhalanxFormation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{W}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
