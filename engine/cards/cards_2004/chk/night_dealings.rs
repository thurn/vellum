// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Dealings {2}{B}{B}
//! Enchantment
//!
//! Whenever a source you control deals damage to another player, put that many theft counters on
//! this enchantment.
//! {2}{B}{B}, Remove X theft counters from this enchantment: Search your library for a nonland card
//! with mana value X, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NightDealings
    .abilities(&[
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Any,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Theft,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}"),
            &[CostPart::remove_x(CounterKind::Theft)],
        ))
        .effect(&search(
            you(),
            Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), mana_value_is_x()]),
            Found::RevealToHand,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
