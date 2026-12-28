// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Nezumi {5}{B}{B}
//! Legendary Creature — Spirit, 6/6
//!
//! Rat offering (You may cast this spell any time you could cast an instant by sacrificing a Rat
//! and paying the difference in mana costs between this and the sacrificed Rat. Mana cost includes
//! color.)
//! Whenever a permanent is put into an opponent's graveyard, that player loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheNezumi
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Rat),
    )])])
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&lose_life(that_player(), 1))])
    .card();
