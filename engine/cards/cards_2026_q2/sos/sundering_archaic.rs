// Generated from the card store by `just card header`: notes go below the end marker.
//! Sundering Archaic {6}
//! Creature — Avatar, 3/3
//!
//! Converge — When this creature enters, exile target nonland permanent an opponent controls with
//! mana value less than or equal to the number of colors of mana spent to cast this creature.
//! {2}: Put target card from a graveyard on the bottom of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunderingArchaic
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    nonland(),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Stat {
                        stat: Stat::ManaValue,
                        cmp: Comparison::AtMost,
                        value: StatValue::Amount(&Amount::Paid(PaidAmount::ColorsSpent)),
                    },
                ]),
            ))
            .effect(&exile(target())),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
