// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Harlequin {2}{R}{R}
//! Creature — Human, 2/4
//!
//! {R}: Exile the top card of your library. If that card is a land card, this creature gets -4/-0
//! until end of turn. Otherwise, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosHarlequin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            if_else(
                Condition::Is(those(), Filter::Types(Types::LAND)),
                &modify(
                    this(),
                    &[Modification::ModifyPt(-4, 0)],
                    Duration::EndOfTurn,
                ),
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();
