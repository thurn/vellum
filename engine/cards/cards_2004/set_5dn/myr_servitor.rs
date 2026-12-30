// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Servitor {1}
//! Artifact Creature — Myr, 1/1
//!
//! At the beginning of your upkeep, if this creature is on the battlefield, each player returns all
//! cards named Myr Servitor from their graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ON_BATTLEFIELD: Condition = Condition::OnBattlefield(Objects::This);

pub static CARD: CardDef = Printed::MyrServitor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&ON_BATTLEFIELD)
            .effect(&Effect::OwnersPut(&return_to_battlefield(cards_in(
                Zone::Graveyard,
                &each_player(),
                Filter::Named("Myr Servitor"),
            )))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
