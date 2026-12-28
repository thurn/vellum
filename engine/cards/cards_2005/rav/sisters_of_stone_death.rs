// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisters of Stone Death {4}{B}{B}{G}{G}
//! Legendary Creature — Gorgon, 7/5
//!
//! {G}: Target creature blocks Sisters of Stone Death this turn if able.
//! {B}{G}: Exile target creature blocking or blocked by Sisters of Stone Death.
//! {2}{B}: Put a creature card exiled with Sisters of Stone Death onto the battlefield under your
//! control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SistersOfStoneDeath
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{B}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Either, &this()),
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&sequence(&[
            choose(
                you(),
                matching(&exiled_with_this(), creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
        ])),
    ])
    .card();
