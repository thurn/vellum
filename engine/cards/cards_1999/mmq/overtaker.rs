// Generated from the card store by `just card header`: notes go below the end marker.
//! Overtaker {1}{U}
//! Creature — Merfolk Spellshaper, 1/1
//!
//! {3}{U}, {T}, Discard a card: Untap target creature and gain control of it until end of turn.
//! That creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 3c92d37a6760, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overtaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{U}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        Effect::Untap(target()),
        modify(target(), &[Modification::Control], Duration::EndOfTurn),
        modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
