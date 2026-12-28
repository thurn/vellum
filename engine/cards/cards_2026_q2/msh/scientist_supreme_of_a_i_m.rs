// Generated from the card store by `just card header`: notes go below the end marker.
//! Scientist Supreme of A.I.M. {U}{B}
//! Legendary Creature — Human Scientist Villain, 2/2
//!
//! Pay 2 life: Copy target activated or triggered ability you control from an artifact source. You
//! may choose new targets for the copy. Activate only during your turn and only once each turn.
//! (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScientistSupremeOfAIM
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(2)]))
        .once_each_turn()
        .during_your_turn()
        .target(&TargetSpec::one(
            TargetKind::Ability,
            Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Types(Types::ARTIFACT),
            ]),
        ))
        .effect(&copy_spell(target()))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
