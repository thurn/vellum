// Generated from the card store by `just card header`: notes go below the end marker.
//! Hologram Stalker {4}{G}{G}
//! Creature — Hirogen Warrior, 2/2
//!
//! When this creature enters, return target permanent card from your graveyard to your hand.
//! Whenever a card leaves your graveyard, create a 3/3 colorless Illusion artifact creature token.
//! This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 061df00f0b71, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hologram Stalker
static ILLUSION: CardDef = Token::IllusionTokenC.card();

pub static CARD: CardDef = Printed::HologramStalker
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&const { Trigger::leaves_graveyard(Players::You, Filter::Any) })
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &ILLUSION, 1)),
    ])
    .card()
    .creating(&[&ILLUSION]);
