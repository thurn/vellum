// Generated from the card store by `just card header`: notes go below the end marker.
//! Katilda and Lier {G}{W}{U}
//! Legendary Creature — Human, 3/3
//!
//! Whenever you cast a Human spell, target instant or sorcery card in your graveyard gains
//! flashback until end of turn. The flashback cost is equal to its mana cost. (You may cast that
//! card from your graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (unread 025030c56abd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KatildaAndLier
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Subtype(Subtype::Human),
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
        ]),
    ))
    .effect(&gain_flashback(target()))])
    .card();
