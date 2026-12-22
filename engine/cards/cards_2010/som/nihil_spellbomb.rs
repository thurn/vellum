// Generated from the card store by `just card header`: notes go below the end marker.
//! Nihil Spellbomb {1}
//! Artifact
//!
//! {T}, Sacrifice this artifact: Exile target player's graveyard.
//! When this artifact is put into a graveyard from the battlefield, you may pay {B}. If you do,
//! draw a card.
// End of the generated card header.
// Phase draft d5582f924d1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NihilSpellbomb
    .abilities(&[
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::player())
            .effect(&exile(graveyard_of(&target_player()))),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
