// Generated from the card store by `just card header`: notes go below the end marker.
//! Resourceful Return {1}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. If you control an artifact, draw a
//! card.
// End of the generated card header.
// Provisional (unread 22ab4fce06e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResourcefulReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
