// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulrich's Kindred {2}{R}
//! Creature — Wolf, 3/2
//!
//! Trample
//! {3}{G}: Target attacking Wolf or Werewolf gains indestructible until end of turn. (Damage and
//! effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlrichsKindred
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Attacking,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
        ])))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
