// Generated from the card store by `just card header`: notes go below the end marker.
//! The Deck of Many Things {5}
//! Legendary Artifact
//!
//! {2}, {T}: Roll a d20 and subtract the number of cards in your hand. If the result is 0 or less,
//! discard your hand.
//! 1—9 | Return a card at random from your graveyard to your hand.
//! 10—19 | Draw two cards.
//! 20 | Put a creature card from any graveyard onto the battlefield under your control. When that
//! creature dies, its owner loses the game.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDeckOfManyThings
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&Effect::roll_d_minus(
            20,
            &Amount::Count(&hand_of(&Players::You)),
            &[Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            }],
            &[
                row(
                    1,
                    9,
                    &[
                        choose_at_random(graveyard_of(&Players::You)),
                        return_to_hand(those()),
                    ],
                ),
                row(10, 19, &[draw(you(), 2)]),
                row(
                    20,
                    20,
                    &[
                        choose(
                            you(),
                            Objects::All {
                                zone: Zone::Graveyard,
                                filter: creature(),
                            },
                            Prompt::new(Purpose::Choose)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_battlefield(&onto_battlefield_under(those(), you())),
                        delay_with(1, those()),
                    ],
                ),
            ],
        )),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .next(),
        )
        .effect(&lose_game(Players::OwnerOf(Objects::TriggeredOn))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECK: &str = Card::TheDeckOfManyThings;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Deck of Many Things discards the hand at a result of 0")
            .rolls(&[2])
            .battlefield(P0, &[DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .hand(P0, &[Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Graveyard, 2),
            ]),
        Scenario::new("The Deck of Many Things returns a card at a result of 1")
            .rolls(&[2])
            .battlefield(P0, &[DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .hand(P0, &[Card::Plains])
            .graveyard(P0, &[Card::Swamp])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
        // The creature's owner loses, not the player who controlled it as it died.
        Scenario::new("The Deck of Many Things makes the dead creature's owner lose")
            .interaction(&[Card::LightningBolt])
            .rolls(&[20])
            .battlefield(P0, &[DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .graveyard(P1, &[Prop::Vanilla])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Card::LightningBolt; 2])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Prop::Vanilla),
                Resolve,
                // The second Lightning Bolt gives the owner something to do before they lose.
                stack(1),
                Resolve,
                wins(ME),
            ]),
    ];
}
