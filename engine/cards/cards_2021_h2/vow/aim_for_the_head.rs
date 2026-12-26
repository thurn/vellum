// Generated from the card store by `just card header`: notes go below the end marker.
//! Aim for the Head {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Exile target Zombie.
//! • Target opponent exiles two cards from their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AimForTheHead
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::Subtype(Subtype::Zombie))],
        ),
        Mode::new(
            &sequence(&[
                choose_cards_among(target_player(), hand_of(&target_player()), 2),
                exile(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card();
