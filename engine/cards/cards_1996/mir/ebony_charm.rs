// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebony Charm {B}
//! Instant
//!
//! Choose one —
//! • Target opponent loses 1 life and you gain 1 life.
//! • Exile up to three target cards from a single graveyard.
//! • Target creature gains fear until end of turn. (It can't be blocked except by artifact
//! creatures and/or black creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonyCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[lose_life(target_player(), 1), gain_life(you(), 1)]),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FEAR)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
