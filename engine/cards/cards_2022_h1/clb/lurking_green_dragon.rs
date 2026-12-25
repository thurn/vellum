// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Green Dragon {3}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! This creature can't attack unless defending player controls a creature with flying.
// End of the generated card header.
// Provisional (unread bf87fb41dbdc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingGreenDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents_controlled_by(
            &Players::DefendingPlayer,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        )),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))])
    .card();
