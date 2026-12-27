// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Grafstone {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Choose a color of a card in your graveyard. Add one mana of that color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Every card. A mana ability may only ask what a graveyard card's type line prints, which an
/// empty conjunction does.
const ANY_CARD: Filter = Filter::All(&[]);

pub static CARD: CardDef = Printed::CorruptedGrafstone
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::colors_in_graveyard(&ANY_CARD)]),
    ])
    .card();
