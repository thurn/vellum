//! The landwalk abilities that "has landwalk of the chosen type" gives for a nonbasic land type, and
//! those that "gains snow landwalk of the chosen type" gives for any.

use super::blocked_by;
use crate::{Ability, BlockedBy, Filter, Objects, Subtype, Supertypes, Types};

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

macro_rules! snow_landwalks {
    ($($land:ident),+ $(,)?) => {
        /// One snow landwalk ability for each land type, the five basic ones first, in the order of
        /// the values a player chooses among ([`crate::ChosenKind::LandType`]): "can't be blocked as
        /// long as defending player controls a snow [type]". A face that says
        /// [`crate::Modification::SnowLandwalkOfChosenType`] lists them with
        /// `.grants(&SNOW_LANDWALKS)`.
        pub static SNOW_LANDWALKS: [Ability; 5 + NONBASIC_LANDWALK_TYPES.len()] = [$(
            Ability::rule_change(&blocked_by(
                Objects::This,
                BlockedBy::DefendingPlayerControls(&Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::SNOW),
                    Filter::Subtype(Subtype::$land),
                ])),
            ))
        ),+];
    };
}

snow_landwalks!(
    Plains, Island, Swamp, Mountain, Forest, Cave, Cloud, Desert, Gate, Lair, Locus, Mine, Planet,
    PowerPlant, Sphere, Tower, Town, Urzas,
);

/// "[Creature] gains landwalk of each of the land types of [land] until end of turn" (CR 702.14a):
/// one instruction for each land type, which gives that type's walk if the land has the type, as
/// it is or last was on the battlefield (CR 608.2h). The basic types give their keyword walks, and
/// each nonbasic one the ability of [`NONBASIC_LANDWALKS`], so the face that says this lists them
/// with `.grants(&NONBASIC_LANDWALKS)`. An array of [`crate::Effect`]s for [`crate::sequence`].
/// A macro, since a `const fn` can't promote an effect that holds its arguments.
#[macro_export]
macro_rules! landwalk_of_each_land_type {
    ($land:expr, $creature:expr) => {
        [
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Plains, AddKeywords($crate::Keywords::PLAINSWALK)
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Island, AddKeywords($crate::Keywords::ISLANDWALK)
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Swamp, AddKeywords($crate::Keywords::SWAMPWALK)
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Mountain, AddKeywords($crate::Keywords::MOUNTAINWALK)
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Forest, AddKeywords($crate::Keywords::FORESTWALK)
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Cave, Grant($crate::GrantIx::new(0))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Cloud, Grant($crate::GrantIx::new(1))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Desert, Grant($crate::GrantIx::new(2))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Gate, Grant($crate::GrantIx::new(3))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Lair, Grant($crate::GrantIx::new(4))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Locus, Grant($crate::GrantIx::new(5))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Mine, Grant($crate::GrantIx::new(6))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Planet, Grant($crate::GrantIx::new(7))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, PowerPlant, Grant($crate::GrantIx::new(8))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Sphere, Grant($crate::GrantIx::new(9))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Tower, Grant($crate::GrantIx::new(10))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Town, Grant($crate::GrantIx::new(11))
            ),
            $crate::landwalk_of_each_land_type!(
                @one $land, $creature, Urzas, Grant($crate::GrantIx::new(12))
            ),
        ]
    };
    (@one $land:expr, $creature:expr, $subtype:ident, $($part:tt)+) => {
        $crate::Effect::If {
            condition: $crate::Condition::Is($land, $crate::Filter::Subtype($crate::Subtype::$subtype)),
            then: &$crate::Effect::Modify {
                objects: $creature,
                modifications: &[$crate::Modification::$($part)+],
                duration: $crate::Duration::EndOfTurn,
            },
            otherwise: None,
        }
    };
}

/// Whether `grants`, those of a face, are one of the lists here: [`NONBASIC_LANDWALKS`] or
/// [`SNOW_LANDWALKS`].
pub fn lists_chosen_landwalks(grants: &[Ability]) -> bool {
    [NONBASIC_LANDWALKS.as_ptr(), SNOW_LANDWALKS.as_ptr()].contains(&grants.as_ptr())
}
