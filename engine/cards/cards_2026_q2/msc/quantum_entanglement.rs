// Generated from the card store by `just card header`: notes go below the end marker.
//! Quantum Entanglement {1}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters and at the beginning of your end step, you may pay {1}{W}. When you
//! do, exile target creature you control, then return that card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (unread e53514a48ac7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect =
    sequence(&[may_pay(you(), mana("{1}{W}")), reflexive(Condition::Did, 2)]);

pub static CARD: CardDef = Printed::QuantumEntanglement
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop, Join::Then]).refers(&[
            (1, Reference::That(ReferenceNoun::Card)),
            (2, Reference::It),
        ]),
        Wording::of(1).joined(&[Join::Stop, Join::Then]),
        Wording::of(2).joined(&[Join::Stop, Join::Then]),
    ])
    .card();
