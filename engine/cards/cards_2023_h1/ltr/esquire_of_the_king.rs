// Generated from the card store by `just card header`: notes go below the end marker.
//! Esquire of the King {W}
//! Creature — Human Soldier, 1/1
//!
//! {4}{W}, {T}: Creatures you control get +1/+1 until end of turn. This ability costs {2} less to
//! activate if you control a legendary creature.
// End of the generated card header.
// Provisional (unread 77e34307fc56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsquireOfTheKing
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{W}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::If {
                condition: &Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                then: &Amount::Fixed(2),
                otherwise: &Amount::Fixed(0),
            })
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
