// Generated from the card store by `just card header`: notes go below the end marker.
//! Atogatog {W}{U}{B}{R}{G}
//! Legendary Creature — Atog, 5/5
//!
//! Sacrifice an Atog creature: Atogatog gets +X/+X until end of turn, where X is the sacrificed
//! creature's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Atogatog
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Atog),
        ]))]))
        .where_x()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Power(Objects::Paid(CostAction::Sacrifice)),
                &Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
