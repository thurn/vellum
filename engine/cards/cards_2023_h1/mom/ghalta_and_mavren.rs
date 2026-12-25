// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalta and Mavren {3}{G}{G}{W}{W}
//! Legendary Creature — Dinosaur Vampire, 12/12
//!
//! Trample
//! Whenever you attack, choose one —
//! • Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the
//! greatest power among other attacking creatures.
//! • Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other
//! attacking creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DINOSAUR: CardDef = Token::DinosaurToken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::sized_by_x()])
    .card();
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

const OTHER_ATTACKERS: Objects =
    Objects::Other(&permanents(Filter::All(&[creature(), Filter::Attacking])));

static DINOSAURS: SizedTokens = SizedTokens {
    player: Players::You,
    token: &DINOSAUR,
    count: Amount::Fixed(1),
    size: Amount::Greatest(Stat::Power, &OTHER_ATTACKERS),
};
static ATTACKING: Arrival = Arrival::attacking(Players::EachOpponent);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &Effect::Bring(Bring::SizedTokensArriving(&DINOSAURS, &ATTACKING)),
        &[],
    ),
    Mode::new(
        &Effect::CreateTokens {
            player: Players::You,
            token: &VAMPIRE,
            count: Amount::Count(&OTHER_ATTACKERS),
            arrival: Arrival::NONE,
        },
        &[],
    ),
]);

pub static CARD: CardDef = Printed::GhaltaAndMavren
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You)).choosing(&MODAL)])
    .card()
    .creating(&[&DINOSAUR, &VAMPIRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
