// Generated from the card store by `just card header`: notes go below the end marker.
//! Charming Scoundrel {1}{R}
//! Creature — Human Rogue, 1/1
//!
//! Haste
//! When this creature enters, choose one —
//! • Discard a card, then draw a card.
//! • Create a Treasure token.
//! • Create a Wicked Role token attached to target creature you control.
// End of the generated card header.
// Provisional (unread 7350413a9b32, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{TREASURE, WICKED_ROLE, create_role};

pub static CARD: CardDef = Printed::CharmingScoundrel
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&sequence(&[discard(you(), 1), draw(you(), 1)]), &[]),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
            Mode::new(
                &Effect::Keyword(&create_role(&WICKED_ROLE, target())),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&TREASURE, &WICKED_ROLE]);
