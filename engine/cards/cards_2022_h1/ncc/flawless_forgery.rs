// Generated from the card store by `just card header`: notes go below the end marker.
//! Flawless Forgery {3}{U}{U}
//! Sorcery
//!
//! Casualty 3 (As you cast this spell, you may sacrifice a creature with power 3 or greater. When
//! you do, copy this spell and you may choose a new target for the copy.)
//! Exile target instant or sorcery card from an opponent's graveyard. Copy that card. You may cast
//! the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlawlessForgery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            may_cast_copy_free(Players::You, those()),
        ]))])
    .casting(&[CastingOption::Casualty(3)])
    .card();
