// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaito, Dancing Shadow {2}{U}{B}
//! Legendary Planeswalker — Kaito, loyalty 3
//!
//! Whenever one or more creatures you control deal combat damage to a player, you may return one of
//! them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this turn
//! rather than only once.
//! +1: Up to one target creature can't attack or block until your next turn.
//! 0: Draw a card.
//! −2: Create a 2/2 colorless Drone artifact creature token with deathtouch and "When this token
//! leaves the battlefield, each opponent loses 2 life and you gain 2 life."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRONE: CardDef = Token::DroneToken
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();

static TWICE_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::This,
        rule: PermanentRule::ActivateLoyaltyTwice,
    },
    when: When::AsUsual,
};

static CANT_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(target()),
    when: When::Never,
};

static CANT_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(target()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::KaitoDancingShadow
    .abilities(&[
        Ability::triggered(&Trigger::combat_damage_batch(
            creature_you_control(),
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            may_choose(
                you(),
                carried_object(),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(
                if_you_do(),
                &change_rule(&TWICE_THIS_TURN, Duration::EndOfTurn),
            ),
        ])),
        Ability::loyalty(1)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                change_rule(&CANT_ATTACK, Duration::UntilYourNextTurn),
                change_rule(&CANT_BLOCK, Duration::UntilYourNextTurn),
            ])),
        Ability::loyalty(0).effect(&draw(you(), 1)),
        Ability::loyalty(-2).effect(&create_tokens(you(), &DRONE, 1)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&DRONE]);
