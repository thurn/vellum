// Generated from the card store by `just card header`: notes go below the end marker.
//! Secure Detention {3}{W}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, create a 1/1 white Soldier creature token.
//! Enchanted permanent can't attack or block, and its activated abilities can't be activated.
// End of the generated card header.
// Provisional (unread c3982a3a2a74, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Secure Detention
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SecureDetention
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SOLDIER]);
