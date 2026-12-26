// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliant Wings {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! Enchanted creature has flying and hexproof.
//! Whenever a creature you control enters, you may pay {1}. If you do, attach this Aura to that
//! creature.
// End of the generated card header.
// Provisional (unread 4b742a3d160d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BrilliantWings
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::HEXPROOF),
            )],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &attach(this(), that_card())),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
