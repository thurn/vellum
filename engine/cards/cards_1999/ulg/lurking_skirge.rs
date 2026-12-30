// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Skirge {1}{B}
//! Enchantment
//!
//! When a creature is put into an opponent's graveyard from the battlefield, if this permanent is
//! an enchantment, it becomes a 3/2 Phyrexian Imp creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "A creature is put into an opponent's graveyard from the battlefield".
const BURIED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::LurkingSkirge
    .abilities(&[Ability::triggered(&BURIED)
        .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Phyrexian),
                Modification::AddSubtype(Subtype::Imp),
            ],
            Duration::Indefinite,
        ))])
    .card();
