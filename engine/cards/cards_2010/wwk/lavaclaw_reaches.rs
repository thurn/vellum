// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavaclaw Reaches
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
//! {1}{B}{R}: Until end of turn, this land becomes a 2/2 black and red Elemental creature with
//! "{X}: This creature gets +X/+0 until end of turn." It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaclawReaches
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::BLACK.union(Colors::RED)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(
        &[Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            this(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))],
    )
    .card();
