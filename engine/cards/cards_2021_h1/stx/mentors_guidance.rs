// Generated from the card store by `just card header`: notes go below the end marker.
//! Mentor's Guidance {2}{U}
//! Sorcery
//!
//! When you cast this spell, copy it if you control a planeswalker, Cleric, Druid, Shaman, Warlock,
//! or Wizard.
//! Scry 1, then draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MENTOR_TYPE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Subtype(Subtype::Cleric),
    Filter::Subtype(Subtype::Druid),
    Filter::Subtype(Subtype::Shaman),
    Filter::Subtype(Subtype::Warlock),
    Filter::Subtype(Subtype::Wizard),
]);

pub static CARD: CardDef = Printed::MentorsGuidance
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[MENTOR_TYPE, yours()]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &copy_spell_keeping_targets(Objects::TriggeredOn),
            )),
        Ability::spell().effect(&sequence(&[scry(you(), 1), draw(you(), 1)])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();
