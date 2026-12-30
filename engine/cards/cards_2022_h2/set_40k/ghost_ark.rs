// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Ark {4}
//! Artifact — Vehicle, 3/3
//!
//! Flying
//! Repair Barge — Whenever this Vehicle becomes crewed, each artifact creature card in your
//! graveyard gains unearth {3} until end of turn.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each artifact creature card in your graveyard".
const YOUR_ARTIFACT_CREATURE_CARDS: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
);

pub static CARD: CardDef = Printed::GhostArk
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_CREWED).effect(&grant_card_ability(
            YOUR_ARTIFACT_CREATURE_CARDS,
            0,
        )),
        Ability::crew(2),
        Ability::unearth_exile(),
    ])
    .grants(&[Ability::unearth(mana("{3}"), 2)])
    .flavor_words(&[FlavorWord::new(0, "Repair Barge")])
    .card();
