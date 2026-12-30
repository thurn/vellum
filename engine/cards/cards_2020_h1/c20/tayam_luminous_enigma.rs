// Generated from the card store by `just card header`: notes go below the end marker.
//! Tayam, Luminous Enigma {1}{W}{B}{G}
//! Legendary Creature — Nightmare Beast, 3/3
//!
//! Each other creature you control enters with an additional vigilance counter on it.
//! {3}, Remove three counters from among creatures you control: Mill three cards, then return a
//! permanent card with mana value 3 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TayamLuminousEnigma
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            CounterKind::Vigilance,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::remove_any_counters_among(
                3,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAYAM: &str = Card::TayamLuminousEnigma;
    const BEARS: &str = Card::GrizzlyBears;
    const RELIC: &str = Card::DarksteelRelic;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tayam pays with counters of two kinds from two creatures")
                .interaction(&[RELIC])
                .permanents(
                    P0,
                    &[
                        Permanent::new(BEARS).counters(CounterKind::PlusOne, 2),
                        Permanent::new(Card::Forest),
                        Permanent::new(Card::Forest),
                        Permanent::new(Card::Forest),
                        Permanent::new(TAYAM).counters(CounterKind::Vigilance, 1),
                    ],
                )
                .graveyard(P0, &[RELIC])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(TAYAM, 1),
                    Resolve,
                    ME.picks(RELIC),
                    ME.controls(RELIC, 1),
                    ME.counters(BEARS, CounterKind::PlusOne, 0),
                    ME.counters(TAYAM, CounterKind::Vigilance, 0),
                ]),
        ];
}
