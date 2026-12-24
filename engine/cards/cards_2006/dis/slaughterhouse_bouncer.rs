// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughterhouse Bouncer {4}{B}
//! Creature — Ogre Warrior, 3/3
//!
//! Hellbent — When this creature dies, if you have no cards in hand, target creature gets -3/-3
//! until end of turn.
// End of the generated card header.
// Provisional (unread 9ffbed07a693, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaughterhouseBouncer
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Hellbent")])
    .card();
