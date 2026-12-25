// Generated from the card store by `just card header`: notes go below the end marker.
//! Graven Abomination {3}
//! Artifact Creature — Horror, 3/1
//!
//! Whenever this creature attacks, exile target card from defending player's graveyard.
// End of the generated card header.
// Provisional (unread 23c7dfdfa678, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravenAbomination
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::DefendingPlayer),
        ))
        .effect(&exile(target()))])
    .card();
