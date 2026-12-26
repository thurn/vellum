// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooftop Nuisance {2}{U}
//! Sorcery
//!
//! Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RooftopNuisance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Casualty(1)])
    .card();
