// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda, Heron's Grace {3}{G}{W}
//! Legendary Creature — Angel, 4/5
//!
//! Flying
//! You and Humans you control have hexproof.
//! {2}, Exile a card from your graveyard: Create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sigarda, Heron's Grace
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::SigardaHeronsGrace
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })
        .in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::exile(1, Zone::Graveyard, Filter::Any)],
        ))
        .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
