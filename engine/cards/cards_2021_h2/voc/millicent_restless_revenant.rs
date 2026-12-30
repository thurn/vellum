// Generated from the card store by `just card header`: notes go below the end marker.
//! Millicent, Restless Revenant {5}{W}{U}
//! Legendary Creature — Spirit Soldier, 4/4
//!
//! Affinity for Spirits (This spell costs {1} less to cast for each Spirit you control.)
//! Flying
//! Whenever Millicent or another nontoken Spirit you control dies or deals combat damage to a
//! player, create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DealtTo, Dealing, Subject, TriggerEvent};

const NONTOKEN_SPIRIT: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Spirit),
    Filter::Not(&Filter::Token),
    Filter::Whose(&Players::You),
]);
static AFFINITY_FOR_SPIRITS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Whose(&Players::You),
    ]))));
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();
static CREATE_SPIRIT: Effect = create_tokens(you(), &SPIRIT, 1);

pub static CARD: CardDef = Printed::MillicentRestlessRevenant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_SPIRITS),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Dies, Subject::ThisOr(NONTOKEN_SPIRIT)) },
        )
        .effect(&CREATE_SPIRIT),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::ThisOr(NONTOKEN_SPIRIT),
                    Dealing::Combat,
                    DealtTo::Player,
                )
            },
        )
        .effect(&CREATE_SPIRIT)
        .in_paragraph_before(),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
