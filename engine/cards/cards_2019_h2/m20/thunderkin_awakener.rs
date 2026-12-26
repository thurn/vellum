// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderkin Awakener {1}{R}
//! Creature — Elemental Shaman, 1/2
//!
//! Haste
//! Whenever this creature attacks, choose target Elemental creature card in your graveyard with
//! toughness less than this creature's toughness. Return that card to the battlefield tapped and
//! attacking. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

/// "Elemental creature card in your graveyard with toughness less than this creature's
/// toughness".
const SMALLER_ELEMENTAL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Elemental),
    yours(),
    Filter::stat(
        Stat::Toughness,
        Comparison::LessThan,
        StatValue::Amount(&Amount::Toughness(Objects::This)),
    ),
]);

pub static CARD: CardDef = Printed::ThunderkinAwakener
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::graveyard_card(SMALLER_ELEMENTAL))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    ..onto_battlefield(target())
                }),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AWAKENER: &str = Card::ThunderkinAwakener;
    const SPARK: &str = Card::SparkElemental;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The toughness compared is the last the Awakener had (CR 608.2h).
        Scenario::new("Thunderkin Awakener that has died still returns the smaller Elemental")
            .interaction(&[BOLT, SPARK])
            .battlefield(P0, &[AWAKENER])
            .graveyard(P0, &[SPARK])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.passes(),
                THEM.passes(),
                ME.attacks_with(AWAKENER),
                THEM.casts(BOLT),
                THEM.targets(AWAKENER),
                Resolve,
                ME.controls(SPARK, 1),
                ME.tapped(SPARK, 1),
            ]),
    ];
}
