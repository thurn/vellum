// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Recruitment {1}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. If it's a Zombie card, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CemeteryRecruitment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Zombie)),
                &draw(you(), 1),
            ),
        ]))])
    .card();
