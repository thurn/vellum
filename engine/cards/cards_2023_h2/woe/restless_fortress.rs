// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Fortress
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {2}{W}{B}: This land becomes a 1/4 white and black Nightmare creature until end of turn. It's
//! still a land.
//! Whenever this land attacks, defending player loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessFortress
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(4)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLACK)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Nightmare),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&sequence(&[
            lose_life(defending_player(), 2),
            gain_life(you(), 2),
        ])),
    ])
    .wordings(&[
        Wording::of(2).refers(&[(1, Reference::It)]),
        Wording::of(3).joined(&[Join::And]),
    ])
    .card();
