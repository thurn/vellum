// Generated from the card store by `just card header`: notes go below the end marker.
//! Whisperwood Elemental {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! At the beginning of your end step, manifest the top card of your library. (Put it onto the
//! battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a
//! creature card.)
//! Sacrifice this creature: Until end of turn, face-up nontoken creatures you control gain "When
//! this creature dies, manifest the top card of your library."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhisperwoodElemental
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&Effect::manifest_top(&Players::You, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::FaceDown),
                Filter::Not(&Filter::Token),
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&Effect::manifest_top(&Players::You, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHISPERWOOD: &str = Card::WhisperwoodElemental;
    const WRATH: &str = Card::WrathOfTheSkies;
    const BEARS: &str = Card::GrizzlyBears;
    const THOPTER: &str = Card::Ornithopter;
    const FOREST: &str = Card::Forest;
    const DETECTIVE: &str = crate::tokens::DETECTIVE_TOKEN;
    const LIBRARY: &[&str] = &[FOREST, FOREST, FOREST, Card::Island];

    /// The opponent's Wrath of the Skies on their turn, with X = 2 and both energy paid, which
    /// destroys each creature of mana value 2 or less. Whisperwood Elemental (mana value 5)
    /// survives it unless it is sacrificed. The game starts at turn 1, so Whisperwood has
    /// already manifested one Forest at its controller's end step, leaving two Forests in the
    /// library; that face-down Forest dies to the wipe without the trigger.
    const fn wrath(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[WRATH])
            .at(2, P1, TurnStep::PrecombatMain)
            .library(P0, LIBRARY)
            .hand(P1, &[WRATH])
            .battlefield(P1, &[Card::Plains; 4])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Whisperwood manifests the top card at the beginning of the end step")
            .permanents(P0, &[Permanent::new(WHISPERWOOD).sick()])
            .library(P0, LIBRARY)
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.face_down(FOREST, 1),
                ME.pt(FOREST, 2, 2),
                ME.has(Zone::Library, FOREST, 2),
            ]),
        wrath("Sacrificed in response to a wipe, each face-up creature manifests as it dies")
            .battlefield(P0, &[WHISPERWOOD, BEARS, THOPTER])
            .actions(&[
                THEM.casts(WRATH),
                THEM.answers(DecisionKind::X, Pick::Number { n: 2 }),
                ME.activates(WHISPERWOOD, 1),
                Resolve,
                ME.has(Zone::Graveyard, WHISPERWOOD, 1),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, THOPTER, 1),
                ME.chooses(DecisionKind::TriggerOrder, BEARS),
                Resolve,
                Resolve,
                ME.face_down(FOREST, 2),
                ME.has(Zone::Library, FOREST, 1),
            ]),
        wrath("A face-down creature does not gain the trigger")
            .battlefield(P0, &[WHISPERWOOD])
            .permanents(P0, &[Permanent::new(BEARS).manifested()])
            .actions(&[
                THEM.casts(WRATH),
                THEM.answers(DecisionKind::X, Pick::Number { n: 2 }),
                ME.activates(WHISPERWOOD, 1),
                Resolve,
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Library, FOREST, 2),
            ]),
        wrath("A token does not gain the trigger")
            // Unyielding Gatekeeper is in the opponent's hand only so that a card of the game
            // creates the Detective token.
            .interaction(&[WRATH, Card::UnyieldingGatekeeper])
            .hand(P1, &[WRATH, Card::UnyieldingGatekeeper])
            .battlefield(P0, &[WHISPERWOOD])
            .permanents(P0, &[Permanent::token(DETECTIVE)])
            .actions(&[
                THEM.casts(WRATH),
                THEM.answers(DecisionKind::X, Pick::Number { n: 2 }),
                ME.activates(WHISPERWOOD, 1),
                Resolve,
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.controls(DETECTIVE, 0),
                ME.has(Zone::Library, FOREST, 2),
            ]),
        // The ability grants the trigger to the creatures there as it resolves (ruling of
        // 2014-11-24), so Hired Blade, flashed in after it, dies to the wipe (X = 3) without it.
        Scenario::new("A creature that arrives after the ability resolves does not gain it")
            .interaction(&[WRATH])
            .at(2, P1, TurnStep::PrecombatMain)
            .library(P0, LIBRARY)
            .battlefield(P0, &[WHISPERWOOD, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Prop::FlashCreature])
            .hand(P1, &[WRATH])
            .battlefield(P1, &[Card::Plains; 5])
            .actions(&[
                THEM.casts(WRATH),
                THEM.answers(DecisionKind::X, Pick::Number { n: 3 }),
                ME.activates(WHISPERWOOD, 1),
                Resolve,
                THEM.passes(),
                ME.casts(Prop::FlashCreature),
                Resolve,
                ME.controls(Prop::FlashCreature, 1),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.has(Zone::Graveyard, Prop::FlashCreature, 1),
                ME.has(Zone::Library, FOREST, 2),
            ]),
        Scenario::new("Whisperwood, sacrificed to pay the cost, does not gain the trigger")
            .battlefield(P0, &[WHISPERWOOD])
            .library(P0, LIBRARY)
            .actions(&[
                ME.activates(WHISPERWOOD, 1),
                Resolve,
                ME.has(Zone::Graveyard, WHISPERWOOD, 1),
                ME.has(Zone::Library, FOREST, 3),
                ME.face_down(FOREST, 0),
            ]),
    ];
}
