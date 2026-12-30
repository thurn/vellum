// Generated from the card store by `just card header`: notes go below the end marker.
//! Expressive Firedancer {1}{R}
//! Creature — Human Sorcerer, 2/2
//!
//! Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of
//! turn. If five or more mana was spent to cast that spell, this creature also gains double strike
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpressiveFiredancer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                if_then(
                    Condition::Compare(
                        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ),
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();
