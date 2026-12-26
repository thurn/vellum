// Generated from the card store by `just card header`: notes go below the end marker.
//! Welcome to the Fold {2}{U}{U}
//! Sorcery
//!
//! Madness {X}{U}{U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
//! Gain control of target creature if its toughness is 2 or less. If this spell's madness cost was
//! paid, instead gain control of that creature if its toughness is X or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Gain control of that creature."
const TAKE: Effect = modify(target(), &[Modification::Control], Duration::Indefinite);

pub static CARD: CardDef = Printed::WelcomeToTheFold
    .casting(&[CastingOption::Madness(mana("{X}{U}{U}"))])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::Paid(CastingKind::Madness),
                &if_then(
                    Condition::Compare(Amount::Toughness(target()), Comparison::AtMost, Amount::X),
                    &TAKE,
                ),
                &if_then(
                    Condition::Compare(
                        Amount::Toughness(target()),
                        Comparison::AtMost,
                        Amount::Fixed(2),
                    ),
                    &TAKE,
                ),
            )),
        Ability::madness(),
    ])
    .card();
