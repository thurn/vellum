// Generated from the card store by `just card header`: notes go below the end marker.
//! Fandaniel, Telophoroi Ascian {4}{B}
//! Legendary Creature — Elder Wizard, 4/5
//!
//! Whenever you cast an instant or sorcery spell, surveil 1.
//! At the beginning of your end step, each opponent may sacrifice a nontoken creature of their
//! choice. Each opponent who doesn't loses 2 life for each instant and sorcery card in your
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE_NONTOKEN_CREATURE: [CostPart; 1] = [CostPart::sacrifice(Filter::All(&[
    Filter::Types(Types::CREATURE),
    nontoken(),
]))];

const INSTANT_AND_SORCERY_IN_GY: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::You,
    filter: instant_or_sorcery(),
};

pub static CARD: CardDef = Printed::FandanielTelophoroiAscian
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&surveil(you(), 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&each_may_pay(
            each_opponent(),
            Cost::of_parts(&SACRIFICE_NONTOKEN_CREATURE),
            &Effect::LoseLife {
                player: Players::Unpaid,
                amount: Amount::Times(2, &Amount::Count(&INSTANT_AND_SORCERY_IN_GY)),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("only opponents who decline sacrifice lose life")
                .seats(3)
                .permanents(
                    P0,
                    &[Permanent::new(Card::FandanielTelophoroiAscian).tapped()],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .battlefield(P2, &[Prop::Vanilla])
                .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
                .actions(&[
                    advance_to(1, TurnStep::End),
                    Resolve,
                    THEM.yes(),
                    Player(P2).no(),
                    THEM.life(20),
                    Player(P2).life(16),
                ]),
        ];
}
