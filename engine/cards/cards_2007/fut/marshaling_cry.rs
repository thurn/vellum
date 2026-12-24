// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshaling Cry {1}{W}{W}
//! Sorcery
//!
//! Creatures you control get +1/+1 and gain vigilance until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
//! Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread cd5015efc75f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshalingCry
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();
