// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliod's Emissary {3}{W}
//! Enchantment Creature — Elk, 3/3
//!
//! Bestow {6}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Whenever this creature or enchanted creature attacks, tap target creature an opponent controls.
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const FACE: Face = Printed::HeliodsEmissary
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::ThisOr(Filter::OneOf(&Objects::AttachedTo)),
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&Effect::Tap(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .casting(&[CastingOption::bestow(mana("{6}{W}"))]);

pub static CARD: CardDef = card(Card::HeliodsEmissary, &[FACE, FACE.bestowed()]);
