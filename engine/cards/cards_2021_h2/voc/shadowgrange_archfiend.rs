// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowgrange Archfiend {6}{B}
//! Creature — Demon, 8/4
//!
//! When this creature enters, each opponent sacrifices a creature with the greatest power among
//! creatures they control. You gain life equal to the greatest power among creatures sacrificed
//! this way.
//! Madness—{2}{B}, Pay 8 life. (If you discard this card, discard it into exile. When you do, cast
//! it for its madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature with the greatest power among creatures they control".
const STRONGEST: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
]);

pub static CARD: CardDef = Printed::ShadowgrangeArchfiend
    .casting(&[CastingOption::MadnessPaying {
        cost: mana("{2}{B}"),
        parts: &[CostPart::Life(8)],
    }])
    .abilities(&[
        when_enters(&sequence(&[
            sacrifice_chosen(each_opponent(), STRONGEST, 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(Stat::Power, &Objects::Sacrificed),
            },
        ])),
        Ability::madness(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHFIEND: &str = Card::ShadowgrangeArchfiend;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shadowgrange Archfiend gains the sacrificed creature's last power")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[ARCHFIEND])
                .permanents(
                    P1,
                    &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 3)],
                )
                .actions(&[
                    ME.casts(ARCHFIEND),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Graveyard, BEARS, 1),
                    ME.life(25),
                ]),
        ];
}
