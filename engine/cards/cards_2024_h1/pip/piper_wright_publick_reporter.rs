// Generated from the card store by `just card header`: notes go below the end marker.
//! Piper Wright, Publick Reporter {1}{U}
//! Legendary Creature — Human Detective, 1/2
//!
//! Whenever Piper Wright deals combat damage to a player, investigate that many times. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
//! Whenever you sacrifice a Clue, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::PiperWrightPublickReporter
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&do_times(&Amount::Carried, &investigate())),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
