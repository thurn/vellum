// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Presence {W}
//! Instant
//!
//! Strive — This spell costs {2}{W} more to cast for each target beyond the first.
//! Any number of target creatures each get +1/+1 and gain indestructible until end of turn. (Damage
//! and effects that say "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (unread a3bd3ce99445, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisPresence
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{2}{W}")),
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
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
