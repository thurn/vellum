// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Akki {4}{R}{R}
//! Legendary Creature — Spirit, 5/5
//!
//! Goblin offering (You may cast this spell any time you could cast an instant by sacrificing a
//! Goblin and paying the difference in mana costs between this and the sacrificed Goblin. Mana cost
//! includes color.)
//! Whenever Patron of the Akki attacks, creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheAkki
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Goblin),
    )])])
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
