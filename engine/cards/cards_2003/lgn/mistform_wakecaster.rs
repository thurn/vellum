// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Wakecaster {4}{U}
//! Creature — Illusion, 2/3
//!
//! Flying
//! {1}: This creature becomes the creature type of your choice until end of turn.
//! {2}{U}{U}, {T}: Choose a creature type. Each creature you control becomes that type until end of
//! turn.
// End of the generated card header.
// Provisional (unread 285cd2f4f6c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistformWakecaster
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP])).effect(&sequence(&[
            choose_value(you(), ChosenKind::CreatureType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::Chosen {
                    kind: ChosenKind::CreatureType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();
