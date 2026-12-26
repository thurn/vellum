// Generated from the card store by `just card header`: notes go below the end marker.
//! Protean Thaumaturge {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! Constellation — Whenever an enchantment you control enters, you may have this creature become a
//! copy of another target creature, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ProteanThaumaturge
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(
            you(),
            &become_copy_except(this(), target(), ExceptIx::new(0)),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(
            you(),
            &become_copy_except(this(), target(), ExceptIx::new(0)),
        ))])
    .card();
