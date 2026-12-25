// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthshaker Khenra {1}{R}
//! Creature — Jackal Warrior, 2/1
//!
//! Haste
//! When this creature enters, target creature with power less than or equal to this creature's
//! power can't block this turn.
//! Eternalize {4}{R}{R} ({4}{R}{R}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Jackal Warrior with no mana cost. Eternalize only as
//! a sorcery.)
// End of the generated card header.
// Provisional (unread abc189cc4049, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthshakerKhenra
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(Stat::Power, Comparison::AtMost, StatValue::SourcePower),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::eternalize(mana("{4}{R}{R}"), 0),
    ])
    .excepts(&[ETERNALIZED])
    .card();
