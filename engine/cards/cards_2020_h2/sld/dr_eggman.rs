// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Eggman {2}{U}{B}{R}
//! Legendary Creature — Human Scientist, 3/6
//!
//! Flying
//! At the beginning of your end step, draw a card. Then each opponent faces a villainous choice —
//! That player discards a card, or you may put a Construct, Robot, or Vehicle card from your hand
//! onto the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Construct, Robot, or Vehicle card."
static MACHINE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Construct),
    Filter::Subtype(Subtype::Robot),
    Filter::Subtype(Subtype::Vehicle),
]);

pub static CARD: CardDef = Printed::DrEggman
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            for_each_player(
                each_opponent(),
                &villainous_choice(
                    that_player(),
                    &[
                        discard(that_player(), 1),
                        sequence(&[
                            may_choose_hidden(
                                you(),
                                cards_in(Zone::Hand, &Players::You, MACHINE),
                                Prompt::new(Purpose::Look)
                                    .most(1)
                                    .places(Place::Battlefield, Place::None),
                            ),
                            put_onto_battlefield(&PutOnto {
                                objects: those(),
                                under: None,
                                tapped: false,
                                linked: false,
                                attacking: None,
                                counters: &[],
                                changed: &[],
                                attacking_if: None,
                                counters_if: None,
                            }),
                        ]),
                    ],
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EGGMAN: &str = Card::DrEggman;
    const SKIFF: &str = Card::SkySkiff;
    const LAND: &str = Card::Island;

    const fn choose(player: Player, n: u64) -> Action {
        player.answers(DecisionKind::Mode, Pick::Number { n })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The first opponent has no card to discard and may still choose that.
        Scenario::new("each opponent of Eggman chooses in turn")
            .interaction(&[SKIFF])
            .seats(3)
            .battlefield(P0, &[EGGMAN])
            .hand(P0, &[SKIFF])
            .library(P0, &[LAND, LAND])
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                choose(THEM, 0),
                choose(Player(P2), 1),
                ME.picks_up_to(SKIFF),
                ME.controls(SKIFF, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Eggman's controller may decline to put a card")
            .interaction(&[SKIFF])
            .battlefield(P0, &[EGGMAN])
            .hand(P0, &[SKIFF])
            .library(P0, &[LAND, LAND])
            .actions(&[
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                choose(THEM, 1),
                ME.done_picking(),
                ME.controls(SKIFF, 0),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
