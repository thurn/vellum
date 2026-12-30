// Generated from the card store by `just card header`: notes go below the end marker.
//! Myrkul, Lord of Bones {4}{W}{B}{G}
//! Legendary Creature — God, 7/5
//!
//! As long as your life total is less than or equal to half your starting life total, Myrkul has
//! indestructible.
//! Whenever another nontoken creature you control dies, you may exile it. If you do, create a token
//! that's a copy of that card, except it's an enchantment and loses all other card types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever another nontoken creature you control dies".
const YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::MyrkulLordOfBones
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(vellum_card::phrases::IS_AT_MOST_HALF_LIFE),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        // The token copies the card as it is in exile, so a creature that died as a copy of another
        // gives a token of its own card.
        Ability::triggered(&YOURS_DIES).effect(&sequence(&[
            may(you(), &exile(that_card_from_your_graveyard())),
            if_then(
                Condition::Did,
                &create_copy_except(you(), those(), ExceptIx::new(0)),
            ),
        ])),
    ])
    .excepts(&[CopyException(&[CopyChange::SetCardTypes(
        Types::ENCHANTMENT,
    )])])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
