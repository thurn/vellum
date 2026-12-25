// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Stand {R}{W}
//! Sorcery
//!
//! Strive — This spell costs {R}{W} more to cast for each target beyond the first.
//! Any number of target creatures each get +2/+0 and gain first strike and vigilance until end of
//! turn.
// End of the generated card header.
// Provisional (unread 91c077f8a50f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateStand
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{R}{W}")),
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
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
