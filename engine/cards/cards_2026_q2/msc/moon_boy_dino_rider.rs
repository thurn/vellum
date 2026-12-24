// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon-Boy, Dino Rider {1}{G}
//! Legendary Creature — Ape Human, 2/2
//!
//! Dinosaur spells you cast cost {1} less to cast.
//! Whenever Moon-Boy attacks while you control a Dinosaur, Moon-Boy gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 852d7fe1c80e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonBoyDinoRider
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Dinosaur),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Dinosaur),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
