// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Ambusher {2}{R}
//! Creature — Vampire Archer, 2/2
//!
//! When this creature enters, if an opponent lost life this turn, it deals X damage to up to one
//! target creature or planeswalker, where X is the number of Vampires you control.
// End of the generated card header.
// Provisional (unread 71cfe8c942ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoldarenAmbusher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .where_x()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
