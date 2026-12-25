// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding the Old Gods {2}{B}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target nonland permanent an opponent controls.
//! II — Search your library for a Forest card, put it onto the battlefield tapped, then shuffle.
//! III — Creatures you control gain deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread efde9282b513, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BindingTheOldGods
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&search(
            you(),
            Filter::Subtype(Subtype::Forest),
            Found::OntoBattlefieldTapped,
        )),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
