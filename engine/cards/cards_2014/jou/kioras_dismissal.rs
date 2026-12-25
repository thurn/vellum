// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora's Dismissal {U}
//! Instant
//!
//! Strive — This spell costs {U} more to cast for each target beyond the first.
//! Return any number of target enchantments to their owners' hands.
// End of the generated card header.
// Provisional (unread 49cac8b7d65c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KiorasDismissal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{U}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
