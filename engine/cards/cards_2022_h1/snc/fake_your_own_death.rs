// Generated from the card store by `just card header`: notes go below the end marker.
//! Fake Your Own Death {1}{B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to
//! the battlefield tapped under its owner's control and you create a Treasure token." (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::PutOnto;

/// "When this creature dies, return it to the battlefield tapped under its owner's control and
/// you create a Treasure token."
const RETURNS_WITH_TREASURE: &[Effect] = &[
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
    create_tokens(you(), &TREASURE, 1),
];
const RETURNS: Ability =
    Ability::triggered(&Trigger::DIES).effect(&sequence(RETURNS_WITH_TREASURE));

pub static CARD: CardDef = Printed::FakeYourOwnDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[RETURNS])
    .card()
    .creating(&[&TREASURE]);
