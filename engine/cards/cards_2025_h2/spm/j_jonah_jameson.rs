// Generated from the card store by `just card header`: notes go below the end marker.
//! J. Jonah Jameson {2}{R}
//! Legendary Creature — Human Citizen, 2/2
//!
//! When J. Jonah Jameson enters, suspect up to one target creature. (A suspected creature has
//! menace and can't block.)
//! Whenever a creature you control with menace attacks, create a Treasure token.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ATTACKS_WITH_MENACE: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::MENACE),
    ])),
);

pub static CARD: CardDef = Printed::JJonahJameson
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(target()),
        )))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        )),
        Ability::triggered(&ATTACKS_WITH_MENACE).effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .card()
    .creating(&[&TREASURE]);
