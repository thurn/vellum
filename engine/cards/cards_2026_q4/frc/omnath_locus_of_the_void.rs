// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of the Void {7}
//! Legendary Creature — Elemental, 6/6
//!
//! Omnath gets +1/+1 for each unspent mana you have.
//! If you would lose unspent mana, that mana becomes colorless instead.
//! Landfall — Whenever a land you control enters, add {C}{C}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const fn unspent(color: ManaColor) -> Amount {
    Amount::UnspentManaOf(Players::You, color)
}

/// Unspent mana of every color and colorless.
const UNSPENT: Amount = Amount::Sum(
    &Amount::Sum(
        &Amount::Sum(&unspent(ManaColor::White), &unspent(ManaColor::Blue)),
        &Amount::Sum(&unspent(ManaColor::Black), &unspent(ManaColor::Red)),
    ),
    &Amount::Sum(&unspent(ManaColor::Green), &unspent(ManaColor::Colorless)),
);

const YOUR_LAND: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OmnathLocusOfTheVoid
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&UNSPENT, &UNSPENT)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Colorless)),
            when: When::AsUsual,
        }),
        Ability::triggered(&YOUR_LAND)
            .landfall()
            .effect(&add_mana_of_kind(
                you(),
                ManaColor::Colorless,
                Amount::Fixed(2),
            )),
    ])
    .card();
