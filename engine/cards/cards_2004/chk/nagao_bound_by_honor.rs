// Generated from the card store by `just card header`: notes go below the end marker.
//! Nagao, Bound by Honor {3}{W}
//! Legendary Creature — Human Samurai, 3/3
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! Whenever Nagao attacks, Samurai creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c233ee0dad76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NagaoBoundByHonor
    .abilities(&[
        Ability::bushido(1),
        whenever_attacks(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Samurai),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
