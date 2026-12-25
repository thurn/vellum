// Generated from the card store by `just card header`: notes go below the end marker.
//! Cling to Dust {B}
//! Instant
//!
//! Exile target card from a graveyard. If it was a creature card, you gain 3 life. Otherwise, you
//! draw a card.
//! Escape—{3}{B}, Exile five other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Provisional (unread 686acc2fa65f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClingToDust
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                if_else(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &gain_life(you(), 3),
                    &draw(you(), 1),
                ),
            ])),
        Ability::escape(),
    ])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Escape {
        cost: mana("{3}{B}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();
