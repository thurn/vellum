// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnottvold Hermit {3}{G}
//! Creature — Troll, 4/4
//!
//! {5}{U/P}: Transform this creature. Activate only as a sorcery. ({U/P} can be paid with either
//! {U} or 2 life.)
//!
//! Chrome Host Hulk
//! Creature — Phyrexian Troll, 5/5
//!
//! Whenever this creature attacks, up to one other target creature has base power and toughness 5/5
//! until end of turn.
// End of the generated card header.
// Provisional (unread 0ca419e018eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GnottvoldHermit,
    PrintedShape::GnottvoldHermit,
    &[
        Printed::GnottvoldHermit.abilities(&[Ability::activated(Cost::mana(mana("{U/P}{5}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::ChromeHostHulk.abilities(&[Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(5),
                )],
                Duration::EndOfTurn,
            ))]),
    ],
);
