// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Deathgorger {5}{B}
//! Creature — Dragon, 3/5
//!
//! Flying, deathtouch
//! When this creature enters, exile up to two target cards from a single graveyard.
//!
//! Dusk Sight {1}{B}
//! Sorcery — Omen
//!
//! Put a +1/+1 counter on up to one target creature. Draw a card. (Then shuffle this card into its
//! owner's library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FeralDeathgorger,
    PrintedShape::FeralDeathgorger,
    &[
        Printed::FeralDeathgorger
            .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
            .abilities(&[when_enters(&exile(target())).target(
                &TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner(),
            )]),
        Printed::DuskSight.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ]))]),
    ],
);
