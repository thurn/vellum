// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur of Attention {3}{G}{G}
//! Creature — Centaur Performer, 3/3
//!
//! When this creature enters, roll five six-sided dice and store those results on it.
//! At the beginning of combat on your turn, you may reroll any number of this creature's stored
//! results.
//! This creature gets +X/+X, where X is the greatest number of stored results on it of the same
//! value.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The greatest number of stored results on it of the same value".
static X: Amount = Amount::LargestStoredResultGroup(Objects::This);

pub static CARD: CardDef = Printed::CentaurOfAttention
    .abilities(&[
        when_enters(&Effect::store_roll_results(this(), 5, 6)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&Effect::reroll_stored_results(this())),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::plus_pt_by(&X, &X)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
