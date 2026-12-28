// Generated from the card store by `just card header`: notes go below the end marker.
//! Atlantis Attacks {5}{U}{U}
//! Sorcery
//!
//! Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 4 or more.)
//! Choose one. If this spell was cast using teamwork, choose both instead.
//! • Target player creates a 6/5 blue Leviathan creature token with hexproof.
//! • Return one or two target nonland permanents to their owners' hands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LEVIATHAN: CardDef = Token::LeviathanToken.keywords(Keywords::HEXPROOF).card();

pub static CARD: CardDef = Printed::AtlantisAttacks
    .abilities(&[Ability::modal(&Modal::both_if_teamwork(&[
        Mode::new(
            &create_tokens(target_player(), &LEVIATHAN, 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::permanent(nonland()).range(1, 2)],
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(4)])
    .card()
    .creating(&[&LEVIATHAN]);
