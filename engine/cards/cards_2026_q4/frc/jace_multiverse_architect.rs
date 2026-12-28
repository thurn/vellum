// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Multiverse Architect {1}{W}{U}{B}{R}
//! Legendary Planeswalker — Jace, loyalty 4
//!
//! At the beginning of combat on each opponent's turn, they may pay {2}. If they don't, creatures
//! they control can't attack Jaces you control this turn.
//! +1: Draw two cards, then put a card from your hand on the bottom of your library.
//! −3: Exile another target planeswalker or creature you control. Reveal cards from the top of your
//! library until you reveal a creature or planeswalker card. Put that card onto the battlefield and
//! the rest on the bottom of your library in a random order.
//! Jace, Multiverse Architect can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

/// "Creatures they control can't attack Jaces you control."
static JACES_PROTECTED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantAttackMatchingPlaneswalkers {
        attackers: Players::ThatPlayer,
        subtype: Subtype::Jace,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::JaceMultiverseArchitect
    .abilities(&[
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachOpponent,
        ))
        .effect(&sequence(&[
            may_pay(that_player(), ManaCost::generic(2)),
            if_then(
                Condition::Not(&Condition::Did),
                &change_rule(&JACES_PROTECTED, Duration::EndOfTurn),
            ),
        ])),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 2),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &Players::You, Filter::Any),
                count: Amount::Fixed(1),
                limit: PickLimit::Exactly,
                prompt: Prompt::new(Purpose::PutOnBottom),
            },
            put_into_library(those(), LibraryPosition::Bottom),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                reveal_until_then(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JACE: &str = Card::JaceMultiverseArchitect;
    const BEARS: &str = Card::GrizzlyBears;

    const TABLE: Scenario = Scenario::setup()
        .battlefield(P0, &[JACE])
        .battlefield(P1, &[BEARS, Card::Forest, Card::Forest])
        .library(P0, &[Card::Island])
        .library(P1, &[Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        // With Jace left out, the player is all the Bears can attack, so nothing asks what.
        TABLE
            .titled("an opponent who doesn't pay can't attack Jace")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.no(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                ME.has_loyalty(JACE, 4),
            ]),
        TABLE
            .titled("an opponent who pays may attack Jace")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.yes(),
                THEM.tapped(Card::Forest, 2),
                THEM.attacks_with(BEARS),
                THEM.chooses(DecisionKind::AttackTarget, JACE),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                ME.has_loyalty(JACE, 2),
            ]),
    ];
}
