// Generated from the card store by `just card header`: notes go below the end marker.
//! Tale of Momo {2}{W}
//! Sorcery
//!
//! This spell costs {2} less to cast if a creature left the battlefield under your control this
//! turn.
//! Search your library and/or graveyard for an Ally creature card, reveal it, and put it into your
//! hand. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (unread d6c8b5e6fcd8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaleOfMomo
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Ally),
            ]),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        }),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
