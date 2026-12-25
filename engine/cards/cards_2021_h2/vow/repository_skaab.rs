// Generated from the card store by `just card header`: notes go below the end marker.
//! Repository Skaab {3}{U}
//! Creature — Zombie, 3/3
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, return target instant or sorcery card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread ef0c656b5e08, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepositorySkaab
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card();
