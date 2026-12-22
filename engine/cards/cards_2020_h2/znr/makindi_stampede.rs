// Generated from the card store by `just card header`: notes go below the end marker.
//! Makindi Stampede {3}{W}{W}
//! Sorcery
//!
//! Creatures you control get +2/+2 until end of turn.
//!
//! Makindi Mesas
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Phase draft 0d9a8b482343: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MakindiStampede,
    PrintedShape::MakindiStampede,
    &[
        Printed::MakindiStampede.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))]),
        Printed::MakindiMesas.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
