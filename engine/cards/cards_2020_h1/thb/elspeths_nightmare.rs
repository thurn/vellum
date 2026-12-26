// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth's Nightmare {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target creature an opponent controls with power 2 or less.
//! II — Target opponent reveals their hand. You choose a noncreature, nonland card from it. That
//! player discards that card.
//! III — Exile target opponent's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElspethsNightmare
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    power_at_most(2),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::chapter(2)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&exile(graveyard_of(&target_player()))),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
