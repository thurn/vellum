// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eternal Wanderer {4}{W}{W}
//! Legendary Planeswalker, loyalty 5
//!
//! No more than one creature can attack The Eternal Wanderer each combat.
//! +1: Exile up to one target artifact or creature. Return that card to the battlefield under its
//! owner's control at the beginning of that player's next end step.
//! 0: Create a 2/2 white Samurai creature token with double strike.
//! −4: For each player, choose a creature that player controls. Each player sacrifices all
//! creatures they control not chosen this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAMURAI: CardDef = Token::SamuraiToken.keywords(Keywords::DOUBLE_STRIKE).card();

static ONE_ATTACKER: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::This,
        rule: PermanentRule::AttackedByAtMost(1),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TheEternalWanderer
    .abilities(&[
        Ability::rule_change(&ONE_ATTACKER),
        Ability::loyalty(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            ))
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(
            &Trigger::step(TurnStep::End, Players::OwnerOf(Objects::Carried)).next(),
        )
        .effect(&return_to_battlefield(carried_object())),
        Ability::loyalty(0).effect(&create_tokens(you(), &SAMURAI, 1)),
        Ability::loyalty(-4).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
                players: each_player(),
                among: creature(),
                prompt: Prompt::new(Purpose::Choose).most(1),
            }),
            sacrifice(except_those(&permanents(creature()))),
        ])),
    ])
    .card()
    .creating(&[&SAMURAI]);
