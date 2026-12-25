// Generated from the card store by `just card header`: notes go below the end marker.
//! Branch of Vitu-Ghazi
//! Land
//!
//! {T}: Add {C}.
//! Disguise {3} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
//! When this land is turned face up, add two mana of any one color. Until end of turn, you don't
//! lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BranchOfVituGhazi
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&add_kept_mana_of_one_color(
            you(),
            Amount::Fixed(2),
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{3}")))])
    .card();
