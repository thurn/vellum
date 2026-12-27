// Generated from the card store by `just card header`: notes go below the end marker.
//! Lashweed Lurker {8}
//! Creature — Eldrazi Horror, 5/4
//!
//! Emerge {5}{G}{U} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, you may put target nonland permanent on top of its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LashweedLurker
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&may(
            you(),
            &put_into_library(target(), LibraryPosition::Top),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::emerge(
        mana("{5}{G}{U}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();
