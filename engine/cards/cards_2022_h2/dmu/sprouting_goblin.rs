// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Goblin {1}{R}
//! Creature — Goblin Druid, 2/2
//!
//! Kicker {G} (You may pay an additional {G} as you cast this spell.)
//! When this creature enters, if it was kicked, search your library for a land card with a basic
//! land type, reveal it, put it into your hand, then shuffle.
//! {R}, {T}, Sacrifice a land: Draw a card.
// End of the generated card header.
// Provisional (unread 9b13d11177b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SproutingGoblin
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Subtype(Subtype::Island),
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Subtype(Subtype::Forest),
                    ]),
                ]),
                Found::RevealToHand,
            )),
        Ability::activated(Cost::of(
            mana("{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ],
        ))
        .effect(&draw(you(), 1)),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
