// Generated from the card store by `just card header`: notes go below the end marker.
//! Uneasy Alliance {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {5}, Sacrifice this Aura: Exile enchanted creature. You create a 1/1 black Ninja creature token.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 144b3ffbe890, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Uneasy Alliance
static NINJA: CardDef = Token::NinjaToken.card();

pub static CARD: CardDef = Printed::UneasyAlliance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&sequence(&[
                exile(Objects::AttachedTo),
                create_tokens(you(), &NINJA, 1),
            ])),
    ])
    .wordings(&[Wording::of(2).says_you_at(&[1]).joined(&[Join::Stop])])
    .card()
    .creating(&[&NINJA]);
