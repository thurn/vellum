// Generated from the card store by `just card header`: notes go below the end marker.
//! Basandra, Battle Seraph {3}{R}{W}
//! Legendary Creature — Angel, 4/4
//!
//! Flying
//! Players can't cast spells during combat.
//! {R}: Target creature attacks this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasandraBattleSeraph
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        })
        .only_if(&Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        }),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
