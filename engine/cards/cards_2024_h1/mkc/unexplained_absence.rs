// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexplained Absence {3}{W}
//! Instant
//!
//! For each player, exile up to one target nonland permanent that player controls. For each
//! permanent exiled this way, its controller cloaks the top card of their library. (To cloak a
//! card, put it onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any
//! time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexplainedAbsence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()).for_each_player())
        .effect(&sequence(&[
            exile(target()),
            // The exiled cards, so a permanent that was not exiled cloaks nothing.
            // A mutated or melded permanent leaves as several cards, and each of them cloaks one,
            // although the text counts it as one permanent.
            for_each_object(
                Objects::ExiledThisWay,
                &Effect::cloak_top(&controller_of(Objects::Each), 1),
            ),
        ]))])
    .card();
