// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonback Assault {3}{G}{U}{R}
//! Enchantment
//!
//! When this enchantment enters, it deals 3 damage to each creature and each planeswalker.
//! Landfall — Whenever a land you control enters, create a 4/4 red Dragon creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Dragonback Assault
static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DragonbackAssault
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                creature(),
                Filter::Types(Types::PLANESWALKER),
            ]))),
            amount: Amount::Fixed(3),
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
