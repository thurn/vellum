// Generated from the card store by `just card header`: notes go below the end marker.
//! Coin of Fate {1}{W}
//! Artifact
//!
//! When this artifact enters, surveil 1.
//! {3}{W}, {T}, Exile two creature cards from your graveyard, Sacrifice this artifact: An opponent
//! chooses one of the exiled cards. You put that card on the bottom of your library and return the
//! other to the battlefield tapped. You become the monarch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoinOfFate
    .abilities(&[
        when_enters(&surveil(you(), 1)),
        Ability::activated(Cost::of(
            mana("{3}{W}"),
            &[
                CostPart::TAP,
                CostPart::exile(2, Zone::Graveyard, creature()),
                CostPart::SACRIFICE,
            ],
        ))
        .effect(&sequence(&[
            choose(
                Players::EachOpponent,
                Objects::ExiledForThisCost,
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Bottom, Place::Battlefield),
            ),
            put_into_library(those(), LibraryPosition::Bottom),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(
                    Objects::ExceptThose(&Objects::ExiledForThisCost),
                    you(),
                )
            }),
            become_monarch(you()),
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COIN: &str = Card::CoinOfFate;
    const BEAR: &str = Prop::Vanilla;
    const OX: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Coin of Fate lets opponent bottom one exiled creature and returns the other tapped",
        )
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                COIN,
            ],
        )
        .graveyard(P0, &[BEAR, OX])
        .library(P0, &[Card::Plains])
        .actions(&[
            ME.activates(COIN, 1),
            Resolve,
            THEM.deciding(DecisionKind::ChooseObject, 2),
            THEM.chooses(DecisionKind::ChooseObject, BEAR),
            ME.has(Zone::Library, BEAR, 1),
            ME.controls(OX, 1),
            ME.has(Zone::Graveyard, COIN, 1),
        ]),
    ];
}
