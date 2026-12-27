// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul, Tyrant of the Cliffs {3}{R}{R}
//! Legendary Creature — Ogre Warrior, 5/4
//!
//! Whenever a creature an opponent controls attacks, if you're the defending player, create a 3/3
//! red Ogre creature token unless that creature's controller pays {3}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OGRE: CardDef = Token::OgreToken.card();
const ATTACKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::KazuulTyrantOfTheCliffs
    .abilities(&[Ability::triggered(&ATTACKED)
        .only_if(&Condition::IsPlayer(you(), defending_player()))
        .effect(&unless_pays(
            &create_tokens(you(), &OGRE, 1),
            controller_of(that_card()),
            mana("{3}"),
        ))])
    .card()
    .creating(&[&OGRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KAZUUL: &str = Card::KazuulTyrantOfTheCliffs;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const SIEGE: &str = Card::InvasionOfZendikar;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature that attacks a battle you protect makes an Ogre")
            .interaction(&[SIEGE])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[KAZUUL])
            .battlefield(P1, &[ELK, SIEGE])
            .actions(&[
                THEM.attacks_with(ELK),
                THEM.chooses(DecisionKind::AttackTarget, SIEGE),
                stack(1),
                Resolve,
                ME.controls(Token::OgreToken.name, 1),
            ]),
        Scenario::new("a creature that attacks another player makes no Ogre")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[KAZUUL])
            .battlefield(P1, &[ELK, BEARS])
            .actions(&[
                THEM.attacks_with(ELK),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P0 }),
                THEM.attacks_with(BEARS),
                THEM.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                stack(1),
                Resolve,
                stack(0),
                ME.controls(Token::OgreToken.name, 1),
            ]),
    ];
}
