// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Stag {1}{G}
//! Enchantment
//!
//! Whenever an opponent plays a land, if this permanent is an enchantment, it becomes a 3/2 Elk
//! Beast creature.
//! Whenever you play a land, if this permanent is a creature, it becomes an enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "Whenever an opponent plays a land".
const OPPONENT_PLAYS: Trigger = Trigger::of(
    TriggerEvent::PlaysLand,
    Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::EachOpponent);
/// "Whenever you play a land".
const YOU_PLAY: Trigger = Trigger::of(
    TriggerEvent::PlaysLand,
    Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::HiddenStag
    .abilities(&[
        Ability::triggered(&OPPONENT_PLAYS)
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Elk),
                    Modification::AddSubtype(Subtype::Beast),
                ],
                Duration::Indefinite,
            )),
        Ability::triggered(&YOU_PLAY)
            .only_if(&Condition::Is(this(), Filter::Types(Types::CREATURE)))
            .effect(&modify(
                this(),
                &[Modification::SetTypes(Types::ENCHANTMENT)],
                Duration::Indefinite,
            )),
    ])
    .card();
