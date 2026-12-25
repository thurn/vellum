// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Pain {6}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated. Draw a card for each creature destroyed this
//! way.
//! Cycling {3}{B}{B} ({3}{B}{B}, Discard this card: Draw a card.)
//! When you cycle this card, all creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 288c34790b1b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecreeOfPain
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            destroy_without_regeneration(permanents(Filter::Types(Types::CREATURE))),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::cycling(mana("{3}{B}{B}")),
        Ability::when_cycled(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
