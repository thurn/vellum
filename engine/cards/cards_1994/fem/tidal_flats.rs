// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Flats {U}
//! Enchantment
//!
//! {U}{U}: For each attacking creature without flying, its controller may pay {1}. If that player
//! doesn't, creatures you control blocking that creature gain first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalFlats
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}{U}"))).effect(&for_each_object(
            permanents(Filter::All(&[
                creature(),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            &sequence(&[
                may_pay(controller_of(Objects::Each), ManaCost::generic(1)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &modify(
                        permanents(Filter::All(&[
                            creature_you_control(),
                            Filter::InCombatWith(CombatSide::Blocking, &Objects::Each),
                        ])),
                        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ]),
        )),
    ])
    .card();
