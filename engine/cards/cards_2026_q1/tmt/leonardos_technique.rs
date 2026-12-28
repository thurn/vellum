// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo's Technique {3}{W}
//! Sorcery
//!
//! Sneak {1}{W} (You may cast this spell for {1}{W} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Return one or two target creature cards each with mana value 3 or less from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeonardosTechnique
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            )
            .range(1, 2),
        )
        .effect(&return_to_battlefield(target()))])
    .wordings(&[Wording::of(0).says_each()])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{W}"))])
    .card();
