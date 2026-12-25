// Generated from the card store by `just card header`: notes go below the end marker.
//! Themberchaud {4}{R}{R}{R}
//! Legendary Creature — Dragon, 5/5
//!
//! Trample
//! When Themberchaud enters, he deals X damage to each other creature without flying and each
//! player, where X is the number of Mountains you control.
//! You may exert Themberchaud as he attacks. When you do, he gains flying until end of turn. (An
//! exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 932619b2a836, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Themberchaud
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Both(
                    each_player(),
                    Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]))),
                ),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
            }),
        Ability::exert(Some(AbilityIx::new(2))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
