// Generated from the card store by `just card header`: notes go below the end marker.
//! The Immortal Weapons {4}{R}
//! Legendary Creature — Human Warrior Hero, 4/4
//!
//! When The Immortal Weapons enter, return target instant or sorcery card from your graveyard to
//! your hand.
//! Whenever you cast a noncreature spell, target creature gets +2/+0 and gains menace until end of
//! turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheImmortalWeapons
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
