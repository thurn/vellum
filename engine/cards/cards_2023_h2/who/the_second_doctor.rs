// Generated from the card store by `just card header`: notes go below the end marker.
//! The Second Doctor {2}{W}{U}
//! Legendary Creature — Time Lord Doctor, 2/4
//!
//! Players have no maximum hand size.
//! How Civil of You — At the beginning of your end step, each player may draw a card. Each opponent
//! who does can't attack you or permanents you control during their next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent who does": you may draw too, and can still attack a battle you control.
const AN_OPPONENT_DOES: Condition = Condition::All(&[
    if_you_do(),
    Condition::IsPlayer(Players::ThatPlayer, Players::EachOpponent),
]);

static CANT_ATTACK_YOU_NEXT_TURN: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttackYouOrYourPermanents(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Any,
    }),
    when: When::Never,
};

pub static CARD: CardDef = Printed::TheSecondDoctor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_player(
            Players::EachPlayer,
            &sequence(&[
                may(that_player(), &draw(that_player(), 1)),
                if_then(
                    AN_OPPONENT_DOES,
                    &change_rule(&CANT_ATTACK_YOU_NEXT_TURN, Duration::DuringTheirNextTurn),
                ),
            ]),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "How Civil of You")])
    .card();
