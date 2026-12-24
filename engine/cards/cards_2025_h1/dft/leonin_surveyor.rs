// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Surveyor {1}{W}
//! Creature — Cat Scout, 2/2
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! During your turn, this creature has first strike.
//! Max speed — {3}, Exile this card from your graveyard: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninSurveyor
    .abilities(&[
        Ability::start_your_engines(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::TurnOf(you())),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::max_speed(
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::This(CostAction::Exile)]))
                .in_graveyard()
                .effect(&draw(you(), 1)),
        ),
    ])
    .card();
