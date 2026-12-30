// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyev Decree {1}{W}
//! Sorcery
//!
//! Detain up to two target creatures your opponents control. (Until your next turn, those creatures
//! can't attack or block and their activated abilities can't be activated.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::LyevDecree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(2, TargetKind::Permanent, THEIRS))
        .effect(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Detain(target()),
        )))])
    .card();
