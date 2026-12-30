// Generated from the card store by `just card header`: notes go below the end marker.
//! Industrial Advancement {3}{R}
//! Enchantment
//!
//! At the beginning of your end step, you may sacrifice a creature. If you do, look at the top X
//! cards of your library, where X is that creature's mana value. You may put a creature card from
//! among them onto the battlefield. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndustrialAdvancement
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
                ),
                if_then(
                    Condition::Did,
                    &dig_looking(
                        you(),
                        Amount::ManaValue(Objects::Sacrificed),
                        Taken::Choose(&Choose {
                            count: 1,
                            up_to: true,
                            filter: Filter::Types(Types::CREATURE),
                            to: PutTo::Battlefield { tapped: false },
                            different: None,
                        }),
                        LibraryRest::Bottom(LibraryOrder::Random),
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ADVANCEMENT: &str = Card::IndustrialAdvancement;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("X is the mana value the sacrificed copy had on the battlefield")
                .interaction(&[Card::Clone])
                .battlefield(
                    P0,
                    &[
                        ADVANCEMENT,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .hand(P0, &[Card::Clone])
                .library(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Prop::GreenCreature,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(Card::Clone),
                    Resolve,
                    ME.picks_up_to(Prop::Vanilla),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Graveyard, Card::Clone, 1),
                    ME.controls(Prop::GreenCreature, 0),
                    // A choice among four cards would be an unscripted decision on the way.
                    advance_to(2, TurnStep::Upkeep),
                ]),
        ];
}
