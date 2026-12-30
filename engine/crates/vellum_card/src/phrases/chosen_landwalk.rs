//! The landwalk abilities that "has landwalk of the chosen type" gives for a nonbasic land type.

use super::blocked_by;
use crate::{Ability, BlockedBy, Filter, Objects, Subtype, Types};

macro_rules! nonbasic_landwalks {
    ($($land:ident),+ $(,)?) => {
        /// The nonbasic land types, in the order of the values a player chooses among
        /// ([`crate::ChosenKind::LandType`]) and of [`NONBASIC_LANDWALKS`].
        pub const NONBASIC_LANDWALK_TYPES: [Subtype; [$(Subtype::$land),+].len()] =
            [$(Subtype::$land),+];

        /// One landwalk ability for each nonbasic land type, in
        /// [`NONBASIC_LANDWALK_TYPES`]' order: "can't be blocked as long as defending player
        /// controls a [type]". A face that says
        /// [`crate::Modification::Chosen`] of [`crate::ChosenKind::LandType`] lists them with
        /// `.grants(&NONBASIC_LANDWALKS)`. A basic land type needs none, since a keyword names
        /// its landwalk.
        pub static NONBASIC_LANDWALKS: [Ability; NONBASIC_LANDWALK_TYPES.len()] = [$(
            Ability::rule_change(&blocked_by(
                Objects::This,
                BlockedBy::DefendingPlayerControls(&Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Subtype(Subtype::$land),
                ])),
            ))
        ),+];
    };
}

nonbasic_landwalks!(
    Cave, Cloud, Desert, Gate, Lair, Locus, Mine, Planet, PowerPlant, Sphere, Tower, Town, Urzas,
);
