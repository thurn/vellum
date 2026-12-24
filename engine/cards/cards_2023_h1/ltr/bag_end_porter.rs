// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag End Porter {3}{G}
//! Creature — Dwarf, 4/4
//!
//! Whenever this creature attacks, it gets +X/+X until end of turn, where X is the number of
//! legendary creatures you control.
// End of the generated card header.
// Provisional (unread e1c57933d1d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BagEndPorter
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
