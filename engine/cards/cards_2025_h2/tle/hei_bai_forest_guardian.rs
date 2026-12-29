// Generated from the card store by `just card header`: notes go below the end marker.
//! Hei Bai, Forest Guardian {3}{G}
//! Legendary Creature — Bear Spirit, 4/4
//!
//! When Hei Bai enters, reveal cards from the top of your library until you reveal a Shrine card.
//! You may put that card onto the battlefield. Then shuffle.
//! {W}{U}{B}{R}{G}, {T}: For each legendary enchantment you control, create a 1/1 colorless Spirit
//! creature token with "This token can't block or be blocked by non-Spirit creatures."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::SPIRIT_AMONG_SPIRITS;

const LEGENDARY_ENCHANTMENTS: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Whose(&Players::You),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

pub static CARD: CardDef = Printed::HeiBaiForestGuardian
    .abilities(&[
        when_enters(&sequence(&[
            reveal_until(you(), Filter::Subtype(Subtype::Shrine)),
            if_then(
                Condition::Is(Objects::LastOfThose, Filter::Any),
                &may(
                    you(),
                    &put_onto_battlefield(&onto_battlefield_under(Objects::LastOfThose, you())),
                ),
            ),
            shuffle(you()),
        ])),
        Ability::activated(Cost::of(mana("{W}{U}{B}{R}{G}"), &[CostPart::TAP])).effect(
            &create_tokens_arriving(
                you(),
                &SPIRIT_AMONG_SPIRITS,
                Amount::Count(&permanents(LEGENDARY_ENCHANTMENTS)),
                Arrival::NONE,
            ),
        ),
    ])
    .card()
    .creating(&[&SPIRIT_AMONG_SPIRITS]);
