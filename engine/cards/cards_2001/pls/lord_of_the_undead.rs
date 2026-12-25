// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Undead {1}{B}{B}
//! Creature — Zombie, 2/2
//!
//! Other Zombie creatures get +1/+1.
//! {1}{B}, {T}: Return target Zombie card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 6f9dd8f26d8d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfTheUndead
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
