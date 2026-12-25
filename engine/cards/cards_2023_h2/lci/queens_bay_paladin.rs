// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen's Bay Paladin {3}{B}{B}
//! Creature — Vampire Knight, 5/4
//!
//! Whenever this creature enters or attacks, return up to one target Vampire card from your
//! graveyard to the battlefield with a finality counter on it. You lose life equal to its mana
//! value. (If a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QueensBayPaladin
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Vampire), yours()]),
            ))
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    attacking_if: None,
                    counters_if: None,
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    changed: &[],
                }),
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
            ]))],
    )
    .card();
