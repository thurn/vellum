// Generated from the card store by `just card header`: notes go below the end marker.
//! The Rani {1}{U}{B}{R}
//! Legendary Creature — Time Lord Scientist, 3/4
//!
//! Whenever The Rani enters or attacks, create a red Aura enchantment token named Mark of the Rani
//! attached to another target creature. That token has enchant creature and "Enchanted creature
//! gets +2/+2 and is goaded."
//! Whenever a goaded creature deals combat damage to one of your opponents, investigate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
use vellum_card::{DealtTo, Dealing, KeywordEffect, Subject};

static MARK: CardDef = Token::MarkOfTheRani
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::TheRani
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::creature().other())
            .effect(&Effect::Keyword(&KeywordEffect::CreateAttached {
                player: Players::You,
                token: &MARK,
                to: target(),
            })),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[creature(), Filter::Goaded])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&investigate()),
    ])
    .card()
    .creating(&[&MARK, &crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
