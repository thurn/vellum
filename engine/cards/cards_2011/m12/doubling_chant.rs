// Generated from the card store by `just card header`: notes go below the end marker.
//! Doubling Chant {5}{G}
//! Sorcery
//!
//! For each creature you control, you may search your library for a creature card with the same
//! name as that creature. Put those cards onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_NAME: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::SameNameAs(&Objects::Each),
]);

pub static CARD: CardDef = Printed::DoublingChant
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_object(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &may(you(), &search(you(), SAME_NAME, Found::KeepWithoutShuffle)),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
        shuffle(you()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANT: &str = Card::DoublingChant;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two creatures with one name find two different cards")
                .hand(P0, &[CHANT])
                .battlefield(
                    P0,
                    &[
                        BEARS,
                        BEARS,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .library(P0, &[BEARS, BEARS, Card::Island])
                .actions(&[
                    ME.casts(CHANT),
                    Resolve,
                    ME.yes(),
                    ME.picks_up_to(BEARS),
                    ME.yes(),
                    ME.picks_up_to(BEARS),
                    ME.controls(BEARS, 4),
                    ME.has_cards(Zone::Library, 1),
                ]),
        ];
}
