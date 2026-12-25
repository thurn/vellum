// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, Corpse Puppet {U}{B}
//! Legendary Creature — Phyrexian Zombie Wizard, 1/3
//!
//! Lifelink, toxic 1
//! Whenever you proliferate, choose one —
//! • If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel, a
//! legendary 3/3 colorless Phyrexian Golem artifact creature token.
//! • Target artifact creature you control gains flying and lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THE_HOLLOW_SENTINEL: CardDef = Token::TheHollowSentinel.card();

const A_HOLLOW_SENTINEL: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Named("The Hollow Sentinel"),
    yours(),
]));

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &if_then(
            Condition::Not(&exists(&A_HOLLOW_SENTINEL)),
            &create_tokens(you(), &THE_HOLLOW_SENTINEL, 1),
        ),
        &[],
    ),
    Mode::new(
        &modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        ),
        &[TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            creature_you_control(),
        ]))],
    ),
]);

pub static CARD: CardDef = Printed::VenserCorpsePuppet
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::proliferates(Players::You)).choosing(&MODAL),
    ])
    .card()
    .creating(&[&THE_HOLLOW_SENTINEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
