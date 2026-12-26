// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Splicer {6}{W}
//! Creature — Phyrexian Artificer, 1/1
//!
//! Whenever this creature or another nontoken Phyrexian you control enters, create X 3/3 colorless
//! Phyrexian Golem artifact creature tokens, where X is the number of opponents you have.
//! Golems you control have indestructible.
// End of the generated card header.
// Provisional (unread 28dcfaf169df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Darksteel Splicer
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Phyrexian),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::DarksteelSplicer
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &PHYREXIAN_GOLEM,
                Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
                Arrival::NONE,
            )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Golem),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
