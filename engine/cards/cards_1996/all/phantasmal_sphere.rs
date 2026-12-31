// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Sphere {1}{U}
//! Creature — Illusion, 0/1
//!
//! Flying
//! At the beginning of your upkeep, put a +1/+1 counter on this creature, then sacrifice this
//! creature unless you pay {1} for each +1/+1 counter on it.
//! When this creature leaves the battlefield, target opponent creates an X/X blue Orb creature
//! token with flying, where X is the number of +1/+1 counters on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static ORB: CardDef = unprinted_token(
    "Orb Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Orb]),
    Colors::BLUE,
    None,
)
.keywords(Keywords::FLYING)
.abilities(&[Ability::sized_by_x()])
.card();

static COUNTED_ORB: SizedTokens = SizedTokens {
    player: Players::Target(SpecIx::new(0)),
    token: &ORB,
    count: Amount::Fixed(1),
    size: Amount::Counters(Objects::This, CounterKind::PlusOne),
};

pub static CARD: CardDef = Printed::PhantasmalSphere
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            unless(
                &sacrifice(this()),
                you(),
                Cost::part(&CostPart::GenericFor(&Amount::Counters(
                    Objects::This,
                    CounterKind::PlusOne,
                ))),
            ),
        ])),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::opponent())
            .effect(&Effect::CreateSizedTokens(&COUNTED_ORB)),
    ])
    .card()
    .creating(&[&ORB]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
