// Generated from the card store by `just card header`: notes go below the end marker.
//! Decommission {2}{W}
//! Instant
//!
//! Destroy target artifact or enchantment.
//! Revolt — If a permanent left the battlefield under your control this turn, you gain 3 life.
// End of the generated card header.
// Provisional (unread 7902bee24040, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Decommission
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 3),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Revolt")])
    .card();
