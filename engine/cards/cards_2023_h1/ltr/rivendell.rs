// Generated from the card store by `just card header`: notes go below the end marker.
//! Rivendell
//! Legendary Land
//!
//! Rivendell enters tapped unless you control a legendary creature.
//! {T}: Add {U}.
//! {1}{U}, {T}: Scry 2. Activate only if you control a legendary creature.
// End of the generated card header.
// Provisional (unread b13431bea22f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rivendell
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&scry(you(), 2)),
    ])
    .card();
