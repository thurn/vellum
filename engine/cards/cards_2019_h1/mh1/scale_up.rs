// Generated from the card store by `just card header`: notes go below the end marker.
//! Scale Up {G}
//! Sorcery
//!
//! Until end of turn, target creature you control becomes a green Wurm with base power and
//! toughness 6/4.
//! Overload {4}{G}{G} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WURM: &[Modification] = &[
    Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(4)),
    Modification::SetColors(Colors::GREEN),
    Modification::AddTypes(Types::CREATURE),
    Modification::SetSubtype(Subtype::Wurm),
];

pub static CARD: CardDef = Printed::ScaleUp
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(target(), WURM, Duration::EndOfTurn)),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            WURM,
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{4}{G}{G}"), 1)])
    .card();
