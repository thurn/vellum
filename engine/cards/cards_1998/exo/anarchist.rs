// Generated from the card store by `just card header`: notes go below the end marker.
//! Anarchist {4}{R}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may return target sorcery card from your graveyard to your hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anarchist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
