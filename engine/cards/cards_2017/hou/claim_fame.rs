// Generated from the card store by `just card header`: notes go below the end marker.
//! Claim {B}
//! Sorcery
//!
//! Return target creature card with mana value 2 or less from your graveyard to the battlefield.
//!
//! Fame {1}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Target creature gets +2/+0 and gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ClaimFame,
    PrintedShape::Claim,
    &[
        Printed::Claim.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target()))]),
        Printed::Fame
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
