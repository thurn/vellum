// Generated from the card store by `just card header`: notes go below the end marker.
//! Baxter Building
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}: Add four mana in any combination of colors.
//! {4}, {T}: Draw a card. Activate only if you control a creature with toughness 4 or greater.
// End of the generated card header.
// Provisional (unread 7f15f4506f42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaxterBuilding
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{4}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                4,
            )],
        ),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    toughness_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
