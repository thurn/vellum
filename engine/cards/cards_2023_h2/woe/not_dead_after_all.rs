// Generated from the card store by `just card header`: notes go below the end marker.
//! Not Dead After All {B}
//! Instant
//!
//! Until end of turn, target creature you control gains "When this creature dies, return it to the
//! battlefield tapped under its owner's control, then create a Wicked Role token attached to it."
//! (Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1
//! life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

static RETURNS: [Ability; 1] = [Ability::triggered(&Trigger::DIES).effect(&sequence(&[
    put_onto_battlefield(&PutOnto {
        objects: this_card_in_graveyard(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
    Effect::Keyword(&create_role(&WICKED_ROLE, those())),
]))];

pub static CARD: CardDef = Printed::NotDeadAfterAll
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&RETURNS)
    .card()
    .creating(&[&WICKED_ROLE]);
