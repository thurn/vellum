// Generated from the card store by `just card header`: notes go below the end marker.
//! The Seedcore
//! Land — Sphere
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast Phyrexian creature spells.
//! Corrupted — {T}: Target 1/1 creature gets +2/+1 until end of turn. Activate only if an opponent
//! has three or more poison counters.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

/// "1/1 creature".
const ONE_ONE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(1)),
    Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::Number(1)),
]);

pub static CARD: CardDef = Printed::TheSeedcore
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Phyrexian),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::TAP)
            .only_if(&CORRUPTED)
            .target(&TargetSpec::permanent(ONE_ONE))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Corrupted")])
    .card();
