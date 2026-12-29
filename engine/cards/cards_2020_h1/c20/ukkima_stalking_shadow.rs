// Generated from the card store by `just card header`: notes go below the end marker.
//! Ukkima, Stalking Shadow {1}{U}{B}
//! Legendary Creature — Whale Wolf, 2/2
//!
//! Partner with Cazur, Ruthless Stalker (When this creature enters, target player may put Cazur
//! into their hand from their library, then shuffle.)
//! Ukkima can't be blocked.
//! When Ukkima leaves the battlefield, it deals X damage to target player and you gain X life,
//! where X is its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UkkimaStalkingShadow
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Cazur, Ruthless Stalker")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Cazur, Ruthless Stalker"),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::LEAVES)
            .where_x()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::Power(Objects::This),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Power(Objects::This),
                },
            ])),
    ])
    .wordings(&[Wording::of(3)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
