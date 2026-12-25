// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia Nalaar, Consul of Revival {R}{W}
//! Legendary Creature — Human Artificer, 2/3
//!
//! Thopters you control have haste.
//! Whenever you play a land from exile or cast a spell from exile, create a 1/1 colorless Thopter
//! artifact creature token with flying.
// End of the generated card header.
// Provisional (unread 226f64478301, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pia Nalaar, Consul of Revival
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PiaNalaarConsulOfRevival
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Thopter),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&const { Trigger::plays_from(Players::You, ZoneSet::EXILE) })
            .effect(&create_tokens(you(), &THOPTER, 1)),
    ])
    .card()
    .creating(&[&THOPTER]);
