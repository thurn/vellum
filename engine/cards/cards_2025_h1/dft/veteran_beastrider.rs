// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Beastrider {1}{G}{W}
//! Creature — Human Knight, 3/4
//!
//! At the beginning of your end step, untap each creature you control.
//! {2}{G}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranBeastrider
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        )),
        Ability::activated(Cost::mana(mana("{2}{G}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
