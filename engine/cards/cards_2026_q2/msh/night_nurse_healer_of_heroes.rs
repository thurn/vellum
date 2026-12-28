// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Nurse, Healer of Heroes {1}{W}
//! Legendary Creature — Human Doctor Hero, 2/1
//!
//! Flash
//! Lifelink
//! When Night Nurse enters, choose target permanent card in your graveyard that was put there from
//! anywhere this turn. Return it to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightNurseHealerOfHeroes
    .keywords(Keywords::FLASH.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                Filter::PutIntoGraveyardThisTurn { from: None },
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
