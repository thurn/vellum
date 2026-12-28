// Generated from the card store by `just card header`: notes go below the end marker.
//! Scotty, Miracle Worker {1}{U}{U}
//! Legendary Creature — Human Artificer, 2/3
//!
//! During your main phase, each card in your graveyard has beam me up. The beam me up cost is equal
//! to that spell's mana cost. Scotty can't be beamed up to cast a spell this way. (Only instant and
//! sorcery spells can be cast this way. You may cast a card from your graveyard for its beam me up
//! cost if you also return another creature you control to its owner's hand. Then exile that
//! spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAM_ME_UP: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[yours(), Filter::InZone(Zone::Graveyard)])),
    condition: Some(during(
        Some(Players::You),
        TurnPoint::Phase(TurnPhase::Main),
    )),
    modifications: &[Modification::GrantBeamMeUp {
        exclude_source: true,
    }],
};

pub static CARD: CardDef = Printed::ScottyMiracleWorker
    .abilities(&[Ability::static_ability(&BEAM_ME_UP)])
    .card();
