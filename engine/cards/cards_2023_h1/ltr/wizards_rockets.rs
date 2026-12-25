// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard's Rockets {1}
//! Artifact
//!
//! This artifact enters tapped.
//! {X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardsRockets
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::of(ManaCost::X, &[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::any_combination(Amount::X)],
        ),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
