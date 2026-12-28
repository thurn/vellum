// Generated from the card store by `just card header`: notes go below the end marker.
//! Carom {1}{W}
//! Instant
//!
//! The next 1 damage that would be dealt to target creature this turn is dealt to another target
//! creature instead.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Carom
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            redirect_next_between_targets(1),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::GrizzlyBears;
    const LIONS: &str = Card::SavannahLions;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("One of a Shock's damage to the first target is dealt to the second")
                .interaction(&[SHOCK])
                .battlefield(P0, &[BEARS, Card::Plains, Card::Plains])
                .hand(P0, &[Card::Carom])
                .battlefield(P1, &[Card::Mountain, LIONS])
                .hand(P1, &[SHOCK])
                .actions(&[
                    ME.passes(),
                    THEM.casts(SHOCK),
                    THEM.targets(BEARS),
                    ME.casts(Card::Carom),
                    ME.targets(BEARS),
                    Resolve,
                    Resolve,
                    ME.controls(BEARS, 1),
                    THEM.has(Zone::Graveyard, LIONS, 1),
                ]),
        ];
}
