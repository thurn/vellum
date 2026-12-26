// Generated from the card store by `just card header`: notes go below the end marker.
//! Fblthp, the Lost {1}{U}
//! Legendary Creature — Homunculus, 1/1
//!
//! When Fblthp enters, draw a card. If it entered from your library or was cast from your library,
//! draw two cards instead.
//! When Fblthp becomes the target of a spell, shuffle Fblthp into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FROM_LIBRARY: Condition = Condition::EnteredOrCastFromYour(Zone::Library);

pub static CARD: CardDef = Printed::FblthpTheLost
    .abilities(&[
        // One ability in two halves: the condition can only be a trigger's whole `only_if`, and
        // how Fblthp entered never changes, so exactly one of them triggers.
        when_enters(&draw(you(), 1)).only_if(&Condition::Not(&FROM_LIBRARY)),
        when_enters(&draw(you(), 2)).only_if(&FROM_LIBRARY),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&shuffle_into(Players::OwnerOf(this()), this())),
    ])
    .card();
