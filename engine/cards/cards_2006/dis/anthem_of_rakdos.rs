// Generated from the card store by `just card header`: notes go below the end marker.
//! Anthem of Rakdos {2}{B}{R}{R}
//! Enchantment
//!
//! Whenever a creature you control attacks, it gets +2/+0 until end of turn and this enchantment
//! deals 1 damage to you.
//! Hellbent — As long as you have no cards in hand, if a source you control would deal damage to a
//! permanent or player, it deals double that damage to that permanent or player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);

const ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(creature_you_control()),
);

pub static CARD: CardDef = Printed::AnthemOfRakdos
    .abilities(&[
        Ability::triggered(&ATTACKS).effect(&sequence(&[
            modify(
                that_card(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(you(), 1),
        ])),
        Ability::replacing(&damage_times(
            &DamageMatch {
                source: yours(),
                to: None,
                combat: None,
            },
            2,
        ))
        .only_if(&NO_CARDS),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .card();
