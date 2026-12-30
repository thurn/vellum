// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Talent {3}{R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, create two tapped Treasure tokens.
//! {1}{R}: Level 2
//! Treasures you control have "{T}, Sacrifice this artifact: Add two mana of any one color."
//! {4}{R}: Level 3
//! Whenever you cast a spell, if mana from a Treasure was spent to cast it, this Class deals damage
//! equal to that spell's mana value to each opponent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::AlchemistsTalent
    .abilities(&[
        when_enters(&create_tapped_tokens(you(), &TREASURE, 2)),
        Ability::level(2, Cost::mana(mana("{1}{R}"))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Treasure),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{4}{R}"))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpentFrom {
                    objects: Objects::TriggeredOn,
                    from: Subtype::Treasure,
                }),
                Comparison::MoreThan,
                Amount::Fixed(0),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(Players::EachOpponent),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            })
            .at_class_level(3),
    ])
    .grants(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(2))])
    .card()
    .creating(&[&TREASURE]);
