// Generated from the card store by `just card header`: notes go below the end marker.
//! Airtight Alibi {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, untap enchanted creature. It gains hexproof until end of turn. If it's
//! suspected, it's no longer suspected.
//! Enchanted creature gets +2/+2 and can't become suspected.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirtightAlibi
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Untap(Objects::AttachedTo),
            modify(
                Objects::AttachedTo,
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(Objects::AttachedTo, Filter::Suspected),
                &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Unsuspect(
                    Objects::AttachedTo,
                ))),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&ATTACHED_CANT_BECOME_SUSPECTED),
    ])
    .card();
