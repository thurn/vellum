// Generated from the card store by `just card header`: notes go below the end marker.
//! Rutherford, Upgraded Ensign {2}{W}
//! Legendary Creature — Human Artificer, 2/2
//!
//! When Rutherford enters, look at the top six cards of your library. You may reveal an artifact
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
//! Whenever you cast a Spacecraft spell, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RutherfordUpgradedEnsign
    .abilities(&[
        when_enters(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Random,
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Spacecraft),
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RUTHERFORD: &str = Card::RutherfordUpgradedEnsign;
    const EQUIPMENT: &str = Prop::Equipment;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an artifact card among the top six goes to hand")
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .hand(P0, &[RUTHERFORD])
                .library(
                    P0,
                    &[
                        Card::Plains,
                        EQUIPMENT,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.casts(RUTHERFORD),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Hand, EQUIPMENT, 1),
                ]),
        ];
}
