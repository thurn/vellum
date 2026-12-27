// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiplash Trap {3}{U}{U}
//! Instant — Trap
//!
//! If an opponent had two or more creatures enter the battlefield under their control this turn,
//! you may pay {U} rather than pay this spell's mana cost.
//! Return two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiplashTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        mana("{U}"),
        &[],
    )])
    .card();
