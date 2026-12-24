// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloomvine Regent {3}{G}{G}
//! Creature — Dragon, 4/5
//!
//! Flying
//! Whenever this creature or another Dragon you control enters, you gain 3 life.
//!
//! Claim Territory {2}{G}
//! Sorcery — Omen
//!
//! Search your library for up to two basic Forest cards, reveal them, put one onto the battlefield
//! tapped and the other into your hand, then shuffle. (Also shuffle this card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::BloomvineRegent,
    PrintedShape::BloomvineRegent,
    &[
        Printed::BloomvineRegent
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&DRAGON_ENTERS).effect(&gain_life(you(), 3))]),
        Printed::ClaimTerritory.abilities(&[Ability::spell().effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::Split {
                first: PutTo::Battlefield { tapped: true },
                rest: PutTo::Hand { reveal: true },
            },
        })]),
    ],
);
