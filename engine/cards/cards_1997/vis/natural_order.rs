// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Order {2}{G}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a green creature.
//! Search your library for a green creature card, put it onto the battlefield, then shuffle.
// End of the generated card header.

use crate::prelude::*;

const GREEN_CREATURE: Filter = Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]);

pub static CARD: CardDef = Printed::NaturalOrder
    .additional_cost(&[CostPart::sacrifice(GREEN_CREATURE)])
    .abilities(&[Ability::spell().effect(&search(you(), GREEN_CREATURE, Found::OntoBattlefield))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORDER: &str = Card::NaturalOrder;

    /// A Forest, Phyrexian Altar, a green creature and forty vanilla creatures.
    const MANY_CREATURES: [&str; 43] = {
        let mut out = [Prop::Vanilla; 43];
        out[0] = Card::Forest;
        out[1] = Card::PhyrexianAltar;
        out[2] = Prop::GreenCreature;
        out
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Natural Order requires a green creature you control")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[ORDER, Card::Island])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: ORDER,
                available: false,
            })]),
        Scenario::new("Phyrexian Altar pays for Natural Order with the creatures it spares")
            .interaction(&[Card::PhyrexianAltar])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::PhyrexianAltar,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Prop::GreenWhiteCreature,
                ],
            )
            .hand(P0, &[ORDER])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: ORDER,
                available: true,
            })]),
        // The Altar must make green mana for the second {G}. The check of the cost once tried
        // white first, and white kept the rest payable while any creature was left, so it
        // sacrificed every creature in turn, a level of recursion each, before green.
        Scenario::new("Phyrexian Altar pays Natural Order's green from many creatures")
            .interaction(&[Card::PhyrexianAltar])
            .battlefield(P0, &MANY_CREATURES)
            .hand(P0, &[ORDER])
            .library(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: ORDER,
                    available: true,
                }),
            ]),
        // The Altar can make two mana, from the two creatures, and the Forest one: three in
        // all, one short of the cost even before a green creature is kept back for it.
        Scenario::new("Phyrexian Altar cannot make up Natural Order's mana from too few creatures")
            .interaction(&[Card::PhyrexianAltar])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::PhyrexianAltar,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[ORDER])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: ORDER,
                available: false,
            })]),
        Scenario::new("Natural Order sacrifices its creature before an opponent can respond")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[ORDER])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Prop::Instant])
            .library(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(ORDER),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.casts(Prop::Instant),
                ME.has(Zone::Graveyard, ORDER, 1),
                ME.controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new("Natural Order trades one green creature for another")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::GreenCreature,
                    Prop::GreenWhiteCreature,
                ],
            )
            .hand(P0, &[ORDER])
            .library(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(ORDER),
                ME.picks(Prop::GreenCreature),
                Resolve,
                ME.picks_up_to(Prop::GreenWhiteCreature),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.controls(Prop::GreenWhiteCreature, 2),
                ME.has(Zone::Library, Prop::GreenCreature, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
        Scenario::new("Natural Order can fail to find a green creature")
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[ORDER])
            .library(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(ORDER),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Library, Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
