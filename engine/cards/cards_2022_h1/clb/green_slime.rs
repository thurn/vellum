// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Slime {2}{G}
//! Creature — Ooze, 2/2
//!
//! Flash
//! When this creature enters, counter target activated or triggered ability from an artifact or
//! enchantment source. If a permanent's ability is countered this way, destroy that permanent.
//! Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target activated or triggered ability from an artifact or enchantment source".
const FROM_ARTIFACT_OR_ENCHANTMENT: TargetSpec = TargetSpec::one(
    TargetKind::Ability,
    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
);

pub static CARD: CardDef = Printed::GreenSlime
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&sequence(&[
            counter(target()),
            destroy(Objects::CounteredSources),
        ]))
        .target(&FROM_ARTIFACT_OR_ENCHANTMENT),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{G}"))])
    .card();
