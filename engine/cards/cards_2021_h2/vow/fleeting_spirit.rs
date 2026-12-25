// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleeting Spirit {1}{W}
//! Creature — Spirit, 3/1
//!
//! {W}, Exile three cards from your graveyard: This creature gains first strike until end of turn.
//! Discard a card: Exile this creature. Return it to the battlefield under its owner's control at
//! the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 54692aef2fb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleetingSpirit
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::exile(3, Zone::Graveyard, Filter::Any)],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&sequence(&[exile(this()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
