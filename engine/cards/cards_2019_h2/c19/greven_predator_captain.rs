// Generated from the card store by `just card header`: notes go below the end marker.
//! Greven, Predator Captain {3}{B}{R}
//! Legendary Creature — Phyrexian Human Warrior, 5/5
//!
//! Menace
//! Greven gets +X/+0, where X is the amount of life you've lost this turn.
//! Whenever Greven attacks, you may sacrifice another creature. If you do, you draw cards equal to
//! that creature's power and you lose life equal to that creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE_ANOTHER: Effect = Effect::SacrificeChosen {
    player: Players::You,
    filter: creature(),
    count: Amount::Fixed(1),
    distinct_types: Types::NONE,
    other: true,
};

pub static CARD: CardDef = Printed::GrevenPredatorCaptain
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may(you(), &SACRIFICE_ANOTHER),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::Draw {
                        player: you(),
                        count: Amount::Power(Objects::Sacrificed),
                    },
                    Effect::LoseLife {
                        player: you(),
                        amount: Amount::Toughness(Objects::Sacrificed),
                    },
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GREVEN: &str = Card::GrevenPredatorCaptain;

    pub const SCENARIOS: &[Scenario] = &[
        // The draw and the life loss read the creature as it last was on the battlefield, and
        // Greven counts that life loss at once.
        Scenario::new("Greven draws and loses life by the sacrificed creature as it last was")
            .battlefield(P0, &[GREVEN])
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2)],
            )
            .library(P0, &[Card::Island; 6])
            .actions(&[
                ME.attacks_with(GREVEN),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has_cards(Zone::Hand, 4),
                ME.life(17),
                ME.pt(GREVEN, 8, 5),
            ]),
    ];
}
