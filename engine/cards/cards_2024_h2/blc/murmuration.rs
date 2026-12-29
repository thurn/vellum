// Generated from the card store by `just card header`: notes go below the end marker.
//! Murmuration {4}{W}
//! Enchantment
//!
//! Birds you control get +1/+1 and have vigilance.
//! At the beginning of your end step, for each spell you've cast this turn, create a 1/2 blue Bird
//! creature token with flying named Storm Crow.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static STORM_CROW: CardDef = Token::StormCrow.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Murmuration
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Bird),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &STORM_CROW,
                Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&STORM_CROW]);
