// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Weaver {4}{B}{B}
//! Creature — Spider Horror, 1/8
//!
//! Reach
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Doom Weaver is paired with another creature, each of those creatures has "When this
//! creature dies, draw cards equal to its power."
// End of the generated card header.
// Provisional (unread a492f1c701dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomWeaver
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
        player: you(),
        count: Amount::Power(Objects::This),
    })])
    .card();
