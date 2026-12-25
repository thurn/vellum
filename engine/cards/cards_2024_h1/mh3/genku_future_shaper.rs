// Generated from the card store by `just card header`: notes go below the end marker.
//! Genku, Future Shaper {2}{W}{U}
//! Legendary Creature — Moonfolk Wizard, 2/5
//!
//! Whenever another nontoken permanent you control leaves the battlefield, choose one that hasn't
//! been chosen this turn. Create a creature token with those characteristics.
//! • 2/2 white Fox with vigilance.
//! • 1/2 blue Moonfolk with flying.
//! • 1/1 black Rat with lifelink.
//! {3}{W}{U}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static FOX: CardDef = Token::FoxToken.keywords(Keywords::VIGILANCE).card();
static MOONFOLK: CardDef = Token::MoonfolkToken.keywords(Keywords::FLYING).card();
static RAT: CardDef = Token::RatToken.keywords(Keywords::LIFELINK).card();

/// "Whenever another nontoken permanent you control leaves the battlefield": each of several that
/// leave together, those that leave with Genku too.
const ANOTHER_LEAVES: Trigger = Trigger::of(
    TriggerEvent::Leaves,
    Subject::Another(Filter::All(&[Filter::Not(&Filter::Token), yours()])),
);

static CHARACTERISTICS: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(&create_tokens(you(), &FOX, 1), &[]),
        Mode::new(&create_tokens(you(), &MOONFOLK, 1), &[]),
        Mode::new(&create_tokens(you(), &RAT, 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::GenkuFutureShaper
    .abilities(&[
        Ability::triggered(&ANOTHER_LEAVES).choosing(&CHARACTERISTICS),
        Ability::activated(Cost::mana(mana("{3}{W}{U}"))).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&FOX, &MOONFOLK, &RAT]);
