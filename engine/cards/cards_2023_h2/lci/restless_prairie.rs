// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Prairie
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {W}.
//! {2}{G}{W}: This land becomes a 3/3 green and white Llama creature until end of turn. It's still
//! a land.
//! Whenever this land attacks, other creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessPrairie
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{G}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN.union(Colors::WHITE)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Llama),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
