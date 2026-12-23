// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Spider, Stark Upgrade {3}
//! Legendary Artifact Creature — Spider Hero, 2/3
//!
//! Vigilance
//! {T}: Put a +1/+1 counter on each artifact creature and/or Vehicle you control.
//! {2}, Remove two +1/+1 counters from among artifacts you control: Draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronSpiderStarkUpgrade
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), creature()]),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                yours(),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove_counters_among(
                CounterKind::PlusOne,
                2,
                Filter::Types(Types::ARTIFACT),
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIDER: &str = Card::IronSpiderStarkUpgrade;
    const THOPTER: &str = Prop::ColorlessCreature;
    const BEAR: &str = Prop::GreenCreature;
    const PLUS: CounterKind = CounterKind::PlusOne;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only artifact creatures and Vehicles you control get a counter")
            .interaction(&[Card::CryptcallerChariot])
            .battlefield(
                P0,
                &[
                    SPIDER,
                    THOPTER,
                    BEAR,
                    Prop::Artifact,
                    Card::CryptcallerChariot,
                ],
            )
            .battlefield(P1, &[THOPTER])
            .actions(&[
                ME.activates(SPIDER, 0),
                Resolve,
                ME.tapped(SPIDER, 1),
                ME.counters(SPIDER, PLUS, 1),
                ME.counters(THOPTER, PLUS, 1),
                ME.counters(Card::CryptcallerChariot, PLUS, 1),
                ME.counters(BEAR, PLUS, 0),
                ME.counters(Prop::Artifact, PLUS, 0),
                THEM.counters(THOPTER, PLUS, 0),
            ]),
        Scenario::new("One counter among your artifacts can't pay for the draw")
            .hand(P0, &[Prop::Equipment])
            .permanents(
                P0,
                &[
                    Permanent::new(SPIDER).counters(PLUS, 1).tapped(),
                    Permanent::new(BEAR).counters(PLUS, 2),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .permanents(P1, &[Permanent::new(THOPTER).counters(PLUS, 2)])
            .actions(&[ME.can_activate(SPIDER, false)]),
    ];
}
