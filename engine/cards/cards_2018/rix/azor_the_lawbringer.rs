// Generated from the card store by `just card header`: notes go below the end marker.
//! Azor, the Lawbringer {2}{W}{W}{U}{U}
//! Legendary Creature — Sphinx, 6/6
//!
//! Flying
//! When Azor enters, each opponent can't cast instant or sorcery spells during that player's next
//! turn.
//! Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent can't cast instant or sorcery spells during that player's next turn."
const NO_INSTANTS_OR_SORCERIES: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(instant_or_sorcery()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::AzorTheLawbringer
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&change_rule(
            &NO_INSTANTS_OR_SORCERIES,
            Duration::DuringTheirNextTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay(you(), mana("{X}{W}{U}{U}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::GainLife {
                        player: you(),
                        amount: Amount::X,
                    },
                    Effect::Draw {
                        player: you(),
                        count: Amount::X,
                    },
                ]),
            ),
        ])),
    ])
    .card();
