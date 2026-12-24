// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Skull {2}
//! Artifact
//!
//! {1}, {T}: Add one mana of any color.
//! {5}, {T}: Transform this artifact.
//!
//! Mystic Monstrosity
//! Artifact Creature — Construct, 5/6
//!
//! Lands you control have "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread d686ec3eddaf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MysticSkull,
    PrintedShape::MysticSkull,
    &[
        Printed::MysticSkull.abilities(&[
            Ability::mana(
                Cost::of(mana("{1}"), &[CostPart::TAP]),
                ManaSet::any_color(1),
            ),
            Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&transform(this())),
        ]),
        Printed::MysticMonstrosity
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                condition: None,
                modifications: &[Modification::grant(0)],
            })])
            .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))]),
    ],
);
