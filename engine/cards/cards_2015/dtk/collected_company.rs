// Generated from the card store by `just card header`: notes go below the end marker.
//! Collected Company {3}{G}
//! Instant
//!
//! Look at the top six cards of your library. Put up to two creature cards with mana value 3 or
//! less from among them onto the battlefield. Put the rest on the bottom of your library in any
//! order.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectedCompany
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        6,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Any),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COCO: &str = Card::CollectedCompany;

    const fn cast_coco(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[COCO])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast_coco("Two eligible creatures enter together and their enter triggers wait together")
            .interaction(&[Card::ElvishVisionary, Card::StitchersSupplier])
            .library(
                P0,
                &[
                    Card::ElvishVisionary,
                    Card::StitchersSupplier,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(COCO),
                Resolve,
                ME.picks_up_to(Card::ElvishVisionary),
                ME.picks_up_to(Card::StitchersSupplier),
                ME.chooses(DecisionKind::TriggerOrder, Card::ElvishVisionary),
                ME.controls(Card::ElvishVisionary, 1),
                ME.controls(Card::StitchersSupplier, 1),
                stack(2),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Graveyard, 4),
            ]),
        cast_coco("A four-drop creature is not offered")
            .library(
                P0,
                &[
                    Prop::GreenCreature,
                    Prop::Shielded,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(COCO),
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(Prop::GreenCreature),
                ME.picks(Prop::Shielded),
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Shielded, 0),
                ME.has_cards(Zone::Library, 5),
            ]),
        cast_coco("Choosing none puts all six cards on the bottom")
            .library(
                P0,
                &[
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(COCO),
                Resolve,
                ME.done_picking(),
                ME.picks(Prop::GreenCreature),
                ME.picks(Prop::Vanilla),
                ME.controls(Prop::GreenCreature, 0),
                ME.controls(Prop::Vanilla, 0),
                ME.has_cards(Zone::Library, 7),
                ME.library_top(&[Card::Island]),
            ]),
        cast_coco("Each creature's mana value counts, not their total")
            .library(
                P0,
                &[
                    Prop::Flier,
                    Prop::FlashCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(COCO),
                Resolve,
                ME.picks_up_to(Prop::Flier),
                ME.picks_up_to(Prop::FlashCreature),
                ME.controls(Prop::Flier, 1),
                ME.controls(Prop::FlashCreature, 1),
                ME.has_cards(Zone::Library, 4),
            ]),
        cast_coco("A library of three cards")
            .library(P0, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(COCO),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.controls(Prop::GreenCreature, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];
}
