// Generated from the card store by `just card header`: notes go below the end marker.
//! Lantern of Revealing {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {4}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the
//! battlefield tapped. If you don't put the card onto the battlefield, you may put it on the bottom
//! of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 1);

const MAY_BOTTOM: Effect = may(you(), &put_into_library(TOP, LibraryPosition::Bottom));

pub static CARD: CardDef = Printed::LanternOfRevealing
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), TOP),
            if_else(
                Condition::Is(TOP, Filter::Types(Types::LAND)),
                &sequence(&[
                    may(
                        you(),
                        &put_onto_battlefield(&PutOnto {
                            tapped: true,
                            ..onto_battlefield(TOP)
                        }),
                    ),
                    if_then(Condition::Not(&Condition::Did), &MAY_BOTTOM),
                ]),
                &MAY_BOTTOM,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LANTERN: &str = Card::LanternOfRevealing;

    const fn look(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[
                    LANTERN,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        look(
            "a land looked at may enter tapped",
            &[Card::Island, Card::Swamp],
        )
        .actions(&[
            ME.activates(LANTERN, 1),
            Resolve,
            ME.yes(),
            ME.controls(Card::Island, 1),
            ME.tapped(Card::Island, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
        look(
            "a land declined may go to the bottom",
            &[Card::Island, Card::Swamp],
        )
        .actions(&[
            ME.activates(LANTERN, 1),
            Resolve,
            ME.no(),
            ME.yes(),
            ME.controls(Card::Island, 0),
            ME.library_top(&[Card::Swamp, Card::Island]),
        ]),
        look(
            "a land declined twice stays on top",
            &[Card::Island, Card::Swamp],
        )
        .actions(&[
            ME.activates(LANTERN, 1),
            Resolve,
            ME.no(),
            ME.no(),
            ME.library_top(&[Card::Island, Card::Swamp]),
        ]),
        look(
            "a nonland card may go to the bottom",
            &[Prop::Sorcery, Card::Swamp],
        )
        .actions(&[
            ME.activates(LANTERN, 1),
            Resolve,
            ME.yes(),
            ME.library_top(&[Card::Swamp, Prop::Sorcery]),
        ]),
        look("an empty library gives the lantern nothing to look at", &[]).actions(&[
            ME.activates(LANTERN, 1),
            Resolve,
            ME.has_cards(Zone::Library, 0),
        ]),
    ];
}
