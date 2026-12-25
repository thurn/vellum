// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Old Benalia {3}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Suspend 5—{W} (Rather than cast this card from your hand, you may pay {W} and exile it with five
//! time counters on it. At the beginning of your upkeep, remove a time counter. When the last is
//! removed, you may cast it without paying its mana cost. It has haste.)
//! When this creature enters, other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4bf756e17622, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfOldBenalia
    .abilities(&[
        Ability::suspend(5, mana("{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        when_enters(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
