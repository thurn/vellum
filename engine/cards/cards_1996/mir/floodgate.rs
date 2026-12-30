// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodgate {3}{U}
//! Creature — Wall, 0/5
//!
//! Defender
//! When this creature has flying, sacrifice it.
//! When this creature leaves the battlefield, it deals damage to each nonblue creature without
//! flying equal to half the number of Islands you control, rounded down.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Floodgate
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Is(
            Objects::This,
            Filter::Keywords(Keywords::FLYING),
        )))
        .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::LEAVES)
            .recipient_first()
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLUE)),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::Half {
                    of: &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ]))),
                    round_up: false,
                },
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLOODGATE: &str = Card::Floodgate;
    const JUMP: &str = Card::Jump;
    const STIFLE: &str = Card::Stifle;

    /// The opponent has a green 2/2, a blue 2/1 and a white 3/1 with flying, and Islands that
    /// don't count.
    const BASE: Scenario = Scenario::setup()
        .interaction(&[JUMP])
        .hand(P0, &[JUMP])
        .battlefield(
            P1,
            &[
                Prop::GreenCreature,
                Prop::Vanilla,
                Prop::Flier,
                Card::Island,
                Card::Island,
            ],
        );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled(
            "Given flying, Floodgate is sacrificed and damages nonblue creatures on the ground",
        )
        .battlefield(
            P0,
            &[
                FLOODGATE,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .actions(&[
            ME.casts(JUMP),
            ME.targets(FLOODGATE),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, FLOODGATE, 1),
            stack(1),
            Resolve,
            THEM.controls(Prop::GreenCreature, 0),
            THEM.controls(Prop::Vanilla, 1),
            THEM.controls(Prop::Flier, 1),
        ]),
        BASE.titled("Half of three Islands is 1 damage")
            .battlefield(P0, &[FLOODGATE, Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(JUMP),
                ME.targets(FLOODGATE),
                Resolve,
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, FLOODGATE, 1),
                THEM.controls(Prop::GreenCreature, 1),
            ]),
        // "If the ability is countered and Floodgate still has flying, it will trigger again
        // immediately."
        BASE.titled("Floodgate's first ability triggers again once it is countered")
            .interaction(&[JUMP, STIFLE])
            .hand(P0, &[JUMP, STIFLE])
            .battlefield(P0, &[FLOODGATE, Card::Island, Card::Island])
            .actions(&[
                ME.casts(JUMP),
                ME.targets(FLOODGATE),
                Resolve,
                stack(1),
                ME.casts(STIFLE),
                Resolve,
                ME.has(Zone::Graveyard, STIFLE, 1),
                ME.controls(FLOODGATE, 1),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, FLOODGATE, 1),
            ]),
    ];
}
