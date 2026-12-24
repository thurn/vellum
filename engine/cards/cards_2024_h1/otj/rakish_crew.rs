// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakish Crew {2}{B}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 red Mercenary creature token with "{T}: Target
//! creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
//! Whenever an outlaw you control dies, each opponent loses 1 life and you gain 1 life. (Assassins,
//! Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

const AN_OUTLAW_YOU_CONTROL_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[Filter::OUTLAW, yours()])),
);

pub static CARD: CardDef = Printed::RakishCrew
    .abilities(&[
        when_enters(&create_tokens(you(), &MERCENARY, 1)),
        Ability::triggered(&AN_OUTLAW_YOU_CONTROL_DIES).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
