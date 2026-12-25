// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller's Chant {B}
//! Sorcery
//!
//! Choose one —
//! • Return target creature card from your graveyard to your hand.
//! • Return two target Zombie cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 892aac266635, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhoulcallersChant
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::exactly(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            )],
        ),
    ]))])
    .card();
