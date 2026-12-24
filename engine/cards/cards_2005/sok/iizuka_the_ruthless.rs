// Generated from the card store by `just card header`: notes go below the end marker.
//! Iizuka the Ruthless {3}{R}{R}
//! Legendary Creature — Human Samurai, 3/3
//!
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! {2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (unread 5c487d6d7ec6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IizukaTheRuthless
    .abilities(&[
        Ability::bushido(2),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Samurai))],
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Samurai),
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
