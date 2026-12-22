// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa, the Traitor {B}{G}{G}
//! Legendary Creature — Phyrexian Zombie Elf, 3/3
//!
//! First strike, deathtouch
//! Whenever a creature an opponent controls dies, you may return target artifact card from your
//! graveyard to your hand.
// End of the generated card header.
// Phase draft efe4d43489aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::GlissaTheTraitor
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FIRST_STRIKE))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
