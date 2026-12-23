// Generated from the card store by `just card header`: notes go below the end marker.
//! Ether {3}{U}
//! Artifact
//!
//! {T}, Exile this artifact: Add {U}. When you next cast an instant or sorcery spell this turn,
//! copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ether
    .abilities(&[
        Ability::mana_then(
            Cost::of_parts(&[CostPart::TAP, CostPart::EXILE]),
            &sequence(&[add_mana(you(), ManaSet::one(ManaColor::Blue)), delay(1)]),
        ),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
