// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroclastic Hellion {4}{R}
//! Creature — Hellion, 4/5
//!
//! When this creature enters, you may return a land you control to its owner's hand. When you do,
//! this creature deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyroclasticHellion
    .abilities(&[
        when_enters(&sequence(&[
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), land()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::PyroclasticHellion;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Returning a land to Pyroclastic Hellion damages each opponent")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[SELF])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(Card::Island),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.controls(Card::Island, 0),
                ME.controls(Card::Mountain, 5),
                Resolve,
                THEM.life(18),
            ]),
        Scenario::new("PyroclasticHellion returns no land when its controller declines")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[SELF])
            .actions(&[
                ME.casts(SELF),
                Resolve,
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::Island, 0),
                ME.controls(Card::Island, 1),
                ME.controls(Card::Mountain, 5),
                THEM.life(20),
            ]),
    ];
}
