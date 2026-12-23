// Generated from the card store by `just card header`: notes go below the end marker.
//! Path to Redemption {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack or block.
//! {5}, Sacrifice this Aura: Exile enchanted creature. Create a 1/1 white Ally creature token.
//! Activate only during your turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Path to Redemption
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::PathToRedemption
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::SACRIFICE]))
            .during_your_turn()
            .effect(&sequence(&[
                exile(Objects::AttachedTo),
                create_tokens(you(), &ALLY, 1),
            ])),
    ])
    .card()
    .creating(&[&ALLY]);
