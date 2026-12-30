// Generated from the card store by `just card header`: notes go below the end marker.
//! Entreat the Dead {X}{X}{B}{B}{B}
//! Sorcery
//!
//! Return X target creature cards from your graveyard to the battlefield.
//! Miracle {X}{B}{B} (You may cast this card for its miracle cost when you draw it if it's the
//! first card you drew this turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntreatTheDead
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{X}{B}{B}"))])
    .card();
