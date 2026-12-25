// Generated from the card store by `just card header`: notes go below the end marker.
//! The Gitrog, Ravenous Ride {3}{B}{G}
//! Legendary Creature — Frog Horror Mount, 6/5
//!
//! Trample, haste
//! Whenever The Gitrog deals combat damage to a player, you may sacrifice a creature that saddled
//! it this turn. If you do, draw X cards, then put up to X land cards from your hand onto the
//! battlefield tapped, where X is the sacrificed creature's power.
//! Saddle 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature that saddled it this turn", which only its controller can sacrifice.
const YOUR_RIDERS: Objects = permanents(Filter::All(&[
    Filter::All(&[creature(), Filter::CrewedOrSaddledThisThisTurn]),
    yours(),
]));

/// "X is the sacrificed creature's power".
const X: Amount = Amount::Power(Objects::Sacrificed);

pub static CARD: CardDef = Printed::TheGitrogRavenousRide
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_choose(you(), YOUR_RIDERS, Prompt::new(Purpose::Sacrifice).most(1)),
            sacrifice(those()),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::Draw {
                        player: you(),
                        count: X,
                    },
                    Effect::ChooseCards {
                        player: you(),
                        among: cards_in(Zone::Hand, &Players::You, land()),
                        count: X,
                        limit: PickLimit::UpTo,
                        prompt: Prompt::new(Purpose::Choose)
                            .places(Place::Battlefield, Place::None),
                    },
                    put_onto_battlefield(&PutOnto {
                        objects: those(),
                        under: None,
                        tapped: true,
                        linked: false,
                        attacking: None,
                        attacking_if: None,
                        counters_if: None,
                        counters: &[],
                        changed: &[],
                    }),
                ]),
            ),
        ])),
        Ability::saddle(1),
    ])
    .card();
