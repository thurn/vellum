// Generated from the card store by `just card header`: notes go below the end marker.
//! Alseid of Life's Bounty {W}
//! Enchantment Creature — Nymph, 1/1
//!
//! Lifelink
//! {1}, Sacrifice this creature: Target creature or enchantment you control gains protection from
//! the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread ae445f8aff40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlseidOfLifesBounty
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
