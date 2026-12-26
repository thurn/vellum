// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigrid, God-Favored {1}{W}{W}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Flash
//! First strike, protection from God creatures
//! When Sigrid enters, exile up to one target attacking or blocking creature until Sigrid leaves
//! the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigridGodFavored
    .keywords(Keywords::FLASH.union(Keywords::FIRST_STRIKE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(&Filter::All(
                &[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::God),
                ],
            )))],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
