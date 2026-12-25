// Generated from the card store by `just card header`: notes go below the end marker.
//! Love Song of Night and Day {2}{W}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — You and target opponent each draw two cards.
//! II — Create a 1/1 white Bird creature token with flying.
//! III — Put a +1/+1 counter on each of up to two target creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Love Song of Night and Day
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LoveSongOfNightAndDay
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 2), draw(target_player(), 2)])),
        Ability::chapter(2).effect(&create_tokens(you(), &BIRD, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&BIRD]);
