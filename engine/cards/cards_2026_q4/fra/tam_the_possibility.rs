// Generated from the card store by `just card header`: notes go below the end marker.
//! Tam, the Possibility {1}{G}{U}
//! Legendary Creature — Gorgon Wizard, 2/4
//!
//! Planeswalker spells you cast cost {1} less to cast.
//! {W}{U}{B}{R}{G}, {T}: Proliferate X times, where X is the number of planeswalker types among
//! planeswalkers you control. (To proliferate, choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PLANESWALKER_TYPES: Amount = Amount::Distinct(
    Quality::PlaneswalkerType,
    &permanents(Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()])),
);

pub static CARD: CardDef = Printed::TamThePossibility
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::PLANESWALKER),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP]))
            .effect(&do_times(&PLANESWALKER_TYPES, &Effect::Proliferate)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAM: &str = Card::TamThePossibility;
    const BASE: Scenario = Scenario::setup().permanents(
        P0,
        &[
            Permanent::new(TAM),
            Permanent::new(Card::JaceBeleren).counters(CounterKind::Loyalty, 3),
            Permanent::new(Card::JaceTheMindSculptor).counters(CounterKind::Loyalty, 3),
            Permanent::new(Card::LilianaOfTheVeil).counters(CounterKind::Loyalty, 3),
            Permanent::new(Card::Plains),
            Permanent::new(Card::Island),
            Permanent::new(Card::Swamp),
            Permanent::new(Card::Mountain),
            Permanent::new(Card::Forest),
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[BASE
        .titled("proliferates once for each planeswalker type")
        .interaction(&[Card::JaceBeleren, Card::LilianaOfTheVeil])
        .actions(&[
            ME.activates(TAM, 1),
            Resolve,
            ME.picks_up_to(Card::JaceBeleren),
            ME.done_picking(),
            ME.picks_up_to(Card::JaceBeleren),
            ME.done_picking(),
            ME.counters(Card::JaceBeleren, CounterKind::Loyalty, 5),
            ME.counters(Card::LilianaOfTheVeil, CounterKind::Loyalty, 3),
        ])];
}
