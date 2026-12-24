// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnbed Protector {7}
//! Creature — Eldrazi, 6/8
//!
//! At the beginning of your end step, return up to one target Eldrazi creature card from your
//! graveyard to your hand. Create two 1/1 colorless Eldrazi Scion creature tokens with "Sacrifice
//! this token: Add {C}."
// End of the generated card header.
// Provisional (unread ebcb7e4cbbc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::SpawnbedProtector
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Eldrazi),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                return_to_hand(target()),
                create_tokens(you(), &ELDRAZI_SCION, 2),
            ])),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);
