// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirgur Island Dragon {5}{U}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//!
//! Skimming Strike {1}{U}
//! Instant — Omen
//!
//! Tap up to one target creature. Draw a card. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DirgurIslandDragon,
    PrintedShape::DirgurIslandDragon,
    &[
        Printed::DirgurIslandDragon
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::ward(Cost::mana(mana("{2}")))]),
        Printed::SkimmingStrike.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[Effect::Tap(target()), draw(you(), 1)]))]),
    ],
);
