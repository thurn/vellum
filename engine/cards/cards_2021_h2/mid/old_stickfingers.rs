// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Stickfingers {X}{B}{G}
//! Legendary Creature — Horror, */*
//!
//! When you cast this spell, reveal cards from the top of your library until you reveal X creature
//! cards. Put all creature cards revealed this way into your graveyard, then put the rest on the
//! bottom of your library in a random order.
//! Old Stickfingers's power and toughness are each equal to the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DEAD_CREATURES: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::OldStickfingers
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::RevealUntilCounted {
            player: you(),
            filter: Filter::Types(Types::CREATURE),
            count: Amount::X,
            then: &Revealed::new(
                PutTo::Graveyard,
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&DEAD_CREATURES, &DEAD_CREATURES)],
        }),
    ])
    .card();
