// Generated from the card store by `just card header`: notes go below the end marker.
//! Exclusion Ritual {4}{W}{W}
//! Enchantment
//!
//! Imprint — When this enchantment enters, exile target nonland permanent.
//! Players can't cast spells with the same name as the exiled card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExclusionRitual
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
                Types::LAND,
            ))))
            .effect(&exile_linked(target())),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::ExiledWithThis),
            when: When::Never,
        }),
    ])
    .card();
