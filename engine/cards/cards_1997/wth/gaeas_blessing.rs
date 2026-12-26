// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Blessing {1}{G}
//! Sorcery
//!
//! Target player shuffles up to three target cards from their graveyard into their library.
//! Draw a card.
//! When this card is put into your graveyard from your library, shuffle your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasBlessing
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
            ])
            .effect(&sequence(&[
                shuffle_into(target_player(), nth_target(1)),
                draw(you(), 1),
            ])),
        Ability::triggered(&Trigger::put_into_graveyard(
            Players::You,
            Some(Zone::Library),
        ))
        .effect(&shuffle_into(you(), graveyard_of(&Players::You))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
