// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Mirror Mage {1}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 4
//!
//! Kicker {2}
//! When Jace enters, if Jace was kicked, create a token that's a copy of Jace, except it's not
//! legendary and its starting loyalty is 1.
//! +1: Scry 2.
//! 0: Draw a card and reveal it. Remove a number of loyalty counters equal to that card's mana
//! value from Jace.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceMirrorMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_copy_except(you(), this(), ExceptIx::new(0))),
        Ability::activated(Cost::loyalty(1)).effect(&scry(you(), 2)),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            draw(you(), 1),
            reveal(those()),
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Loyalty),
                count: Amount::ManaValue(those()),
                up_to: false,
            }),
        ])),
    ])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::StartingLoyalty(1),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
