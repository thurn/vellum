// Generated from the card store by `just card header`: notes go below the end marker.
//! Orb of Dragonkind {1}{R}
//! Artifact
//!
//! {1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells
//! or activate abilities of Dragons.
//! {R}, {T}, Sacrifice this artifact: Look at the top seven cards of your library. You may reveal a
//! Dragon card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread 5450fda061ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrbOfDragonkind
    .abilities(&[
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Dragon),
            from: ZoneSet::ALL,
            also: AlsoPays::AbilitiesOf(&Filter::Subtype(Subtype::Dragon)),
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &dig(
                you(),
                7,
                Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Dragon))),
                LibraryOrder::Random,
            ),
        ),
    ])
    .card();
