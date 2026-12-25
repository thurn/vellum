// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion's Landing {W}
//! Legendary Enchantment
//!
//! When Legion's Landing enters, create a 1/1 white Vampire creature token with lifelink.
//! When you attack with three or more creatures, transform Legion's Landing.
//!
//! Adanto, the First Fort
//! Legendary Land
//!
//! (Transforms from Legion's Landing.)
//! {T}: Add {W}.
//! {2}{W}, {T}: Create a 1/1 white Vampire creature token with lifelink.
// End of the generated card header.
// Provisional (unread 0d8fc1b56675, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Legion's Landing // Adanto, the First Fort
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef =
    card_with_shape(
        Card::LegionsLanding,
        PrintedShape::LegionsLanding,
        &[
            Printed::LegionsLanding.abilities(&[
                when_enters(&create_tokens(you(), &VAMPIRE, 1)),
                Ability::triggered(&Trigger::attack_with(
                    Players::You,
                    creature(),
                    Declared::at_least(3),
                ))
                .effect(&transform(this())),
            ]),
            Printed::AdantoTheFirstFort.abilities(&[
                Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
                Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
                    .effect(&create_tokens(you(), &VAMPIRE, 1)),
            ]),
        ],
    )
    .creating(&[&VAMPIRE]);
