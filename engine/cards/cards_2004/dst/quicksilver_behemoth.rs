// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Behemoth {6}{U}
//! Creature — Beast, 4/5
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it
//! only if it's on the battlefield.)
// End of the generated card header.
// Provisional (unread b66b8d48d711, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(3);

pub static CARD: CardDef = Printed::QuicksilverBehemoth
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
