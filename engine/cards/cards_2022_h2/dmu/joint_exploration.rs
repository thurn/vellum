// Generated from the card store by `just card header`: notes go below the end marker.
//! Joint Exploration {1}{U}
//! Instant
//!
//! Kicker {G} (You may pay an additional {G} as you cast this spell.)
//! Scry 2, then draw a card. If this spell was kicked, you may put a land card from your hand onto
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JointExploration
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 2),
        draw(you(), 1),
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
