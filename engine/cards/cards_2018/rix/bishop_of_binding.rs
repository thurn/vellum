// Generated from the card store by `just card header`: notes go below the end marker.
//! Bishop of Binding {3}{W}
//! Creature — Vampire Cleric, 1/1
//!
//! When this creature enters, exile target creature an opponent controls until this creature leaves
//! the battlefield.
//! Whenever this creature attacks, target Vampire gets +X/+X until end of turn, where X is the
//! power of the exiled card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::BishopOfBinding
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vampire),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::ExiledWithThis),
                    &Amount::Power(Objects::ExiledWithThis),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
