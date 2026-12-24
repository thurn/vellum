// Generated from the card store by `just card header`: notes go below the end marker.
//! Dáin's Company {R}{W}
//! Creature — Dwarf Warrior, 2/2
//!
//! This creature has lifelink as long as you control another Dwarf.
//! When this creature enters, look at the top four cards of your library. You may reveal a Dwarf or
//! Equipment card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread 4c7178a8b866, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DainsCompany
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Dwarf),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        when_enters(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Subtype(Subtype::Equipment),
            ]))),
            LibraryOrder::Random,
        )),
    ])
    .card();
