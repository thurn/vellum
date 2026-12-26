// Generated from the card store by `just card header`: notes go below the end marker.
//! Blex, Vexing Pest {2}{G}
//! Legendary Creature — Pest, 3/2
//!
//! Other Pests, Bats, Insects, Snakes, and Spiders you control get +1/+1.
//! When Blex dies, you gain 4 life.
//!
//! Search for Blex {2}{B}{B}
//! Sorcery
//!
//! Look at the top five cards of your library. You may put any number of them into your hand and
//! the rest into your graveyard. You lose 3 life for each card you put into your hand this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlexVexingPest,
    PrintedShape::BlexVexingPest,
    &[
        Printed::BlexVexingPest.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    yours(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Pest),
                        Filter::Subtype(Subtype::Bat),
                        Filter::Subtype(Subtype::Insect),
                        Filter::Subtype(Subtype::Snake),
                        Filter::Subtype(Subtype::Spider),
                    ]),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 4)),
        ]),
        Printed::SearchForBlex.abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(5),
                take: Taken::Choose(&Choose {
                    count: u8::MAX,
                    up_to: true,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Times(3, &Amount::ThatMany),
            },
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLEX: &str = Card::BlexVexingPest;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Search for Blex loses 3 life only for each card put into hand")
                .battlefield(P0, &[Card::Swamp; 4])
                .hand(P0, &[BLEX])
                .library(
                    P0,
                    &[
                        Card::Forest,
                        Card::Plains,
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .actions(&[
                    ME.casts_face(BLEX, FaceIx::BACK),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    ME.picks_up_to(Card::Plains),
                    ME.done_picking(),
                    ME.has(Zone::Hand, Card::Forest, 1),
                    ME.has(Zone::Graveyard, Card::Mountain, 2),
                    ME.life(14),
                ]),
        ];
}
