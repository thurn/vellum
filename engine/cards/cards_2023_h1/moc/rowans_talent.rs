// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan's Talent {2}{R}{R}
//! Enchantment — Aura
//!
//! Enchant planeswalker
//! Enchanted planeswalker has "[+1]: Up to one target creature gets +2/+0 and gains first strike
//! and trample until end of turn."
//! Whenever you activate a loyalty ability of enchanted planeswalker, copy that ability. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Act, Acts, Subject};

/// "Whenever you activate a loyalty ability of enchanted planeswalker".
static LOYALTY: Trigger = Trigger::of(
    TriggerEvent::Acts(Acts::of(Act::ActivatesLoyalty)),
    Subject::A(Filter::OneOf(&Objects::AttachedTo)),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::RowansTalent
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&LOYALTY).effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .grants(&[Ability::activated(Cost::loyalty(1))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
