// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisible Woman, Sue Storm {4}{W}
//! Legendary Creature — Human Hero, 2/5
//!
//! Lifelink
//! Whenever you put one or more +1/+1 counters on one or more other Heroes you control, you may
//! create a 0/4 colorless Wall creature token with defender.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WALL: CardDef = Token::WallTokenC04.keywords(Keywords::DEFENDER).card();

const COUNTERS_ON_OTHER_HEROES: Trigger = Trigger::counters_put_on_any(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::InvisibleWomanSueStorm
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&COUNTERS_ON_OTHER_HEROES)
        .effect(&may(you(), &create_tokens(you(), &WALL, 1)))])
    .card()
    .creating(&[&WALL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOMAN: &str = Card::InvisibleWomanSueStorm;
    const HERO: &str = Card::AmateurHero;
    const ROAR: &str = Card::InspiringRoar;
    const GROWTH: &str = Card::Battlegrowth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Counters put on two other Heroes at once create one Wall")
            .interaction(&[ROAR, HERO])
            .battlefield(
                P0,
                &[
                    WOMAN,
                    HERO,
                    HERO,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[ROAR])
            .actions(&[
                ME.casts(ROAR),
                Resolve,
                stack(1),
                Resolve,
                ME.yes(),
                stack(0),
                ME.controls("Wall Token", 1),
            ]),
        Scenario::new("A counter put on Invisible Woman or an opponent's Hero creates no Wall")
            .interaction(&[GROWTH, HERO])
            .battlefield(P0, &[WOMAN, Card::Forest, Card::Forest])
            .battlefield(P1, &[HERO])
            .hand(P0, &[GROWTH, GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(WOMAN),
                Resolve,
                stack(0),
                ME.casts(GROWTH),
                ME.targets(HERO),
                Resolve,
                stack(0),
                ME.controls("Wall Token", 0),
            ]),
    ];
}
