// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenny Flint {1}{U}{R}
//! Legendary Creature — Human Detective, 2/2
//!
//! Partner with Madame Vastra
//! First strike
//! Training (Whenever this creature attacks with another creature with greater power, put a +1/+1
//! counter on this creature.)
//! Whenever you sacrifice a Clue or Food, put a +1/+1 counter on another target creature you
//! control.
// End of the generated card header.
// Provisional (unread 9d99a83280ac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Subtype(Subtype::Clue),
        Filter::Subtype(Subtype::Food),
    ])),
);

pub static CARD: CardDef = Printed::JennyFlint
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Madame Vastra")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Madame Vastra"))),
        Ability::TRAINING,
        Ability::triggered(&TRIGGER_0)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
