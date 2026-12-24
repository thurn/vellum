// Generated from the card store by `just card header`: notes go below the end marker.
//! Protect the Negotiators {1}{U}
//! Instant
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! If this spell was kicked, create a 1/1 white Soldier creature token.
//! Counter target spell unless its controller pays {1} for each creature you control.
// End of the generated card header.
// Provisional (unread 4c43435be6ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Protect the Negotiators
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::ProtectTheNegotiators
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &create_tokens(you(), &SOLDIER, 1),
            ),
            unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Count(&permanents(
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )))),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SOLDIER]);
