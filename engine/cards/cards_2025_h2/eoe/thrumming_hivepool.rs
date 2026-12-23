// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrumming Hivepool {6}
//! Artifact
//!
//! Affinity for Slivers (This spell costs {1} less to cast for each Sliver you control.)
//! Slivers you control have double strike and haste.
//! At the beginning of your upkeep, create two 1/1 colorless Sliver creature tokens.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thrumming Hivepool
static SLIVER: CardDef = Token::SliverToken.card();

pub static CARD: CardDef =
    Printed::ThrummingHivepool
        .abilities(&[
            Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
                &permanents(Filter::All(&[Filter::Subtype(Subtype::Sliver), yours()])),
            ))),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Sliver), yours()])),
                condition: None,
                modifications: &[Modification::AddKeywords(
                    Keywords::DOUBLE_STRIKE.union(Keywords::HASTE),
                )],
            }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &SLIVER, 2)),
        ])
        .card()
        .creating(&[&SLIVER]);
