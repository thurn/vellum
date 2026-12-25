// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwaihir the Windlord {4}{W}{U}
//! Legendary Creature — Bird Noble, 4/4
//!
//! This spell costs {2} less to cast as long as you've drawn two or more cards this turn.
//! Flying, vigilance
//! Other Birds you control have vigilance.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GwaihirTheWindlord
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Bird),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
    ])
    .card();
