// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzium Skin {U}
//! Instant
//!
//! Target creature you control gets +0/+1 and gains hexproof until end of turn.
//! Overload {1}{U} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::MizziumSkin
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, FILTER))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(0, 1),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            )),
        Ability::spell().effect(&modify(
            permanents(FILTER),
            &[
                Modification::ModifyPt(0, 1),
                Modification::AddKeywords(Keywords::HEXPROOF),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{1}{U}"), 1)])
    .card();
