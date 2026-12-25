// Generated from the card store by `just card header`: notes go below the end marker.
//! March of the Drowned {B}
//! Sorcery
//!
//! Choose one —
//! • Return target creature card from your graveyard to your hand.
//! • Return two target Pirate cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread ec9d2f14179b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchOfTheDrowned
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
                    Filter::Subtype(Subtype::Pirate),
                    Filter::Whose(&Players::You),
                ]),
            )],
        ),
    ]))])
    .card();
