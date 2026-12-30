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
        Ability::triggered(&Trigger::step(TurnStep::End, you()))
            .effect(&Effect::manifest_top(&Players::You, 1)),
        Ability::activated(Cost::part(&CostPart::SACRIFICE)).effect(&modify(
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
    const BOLT: &str = Card::LightningBolt;
    const SPAWN: &str = "Eldrazi Spawn Token";
    const SACRIFICE: Action = ME.activates(WHISPERWOOD, 1);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("At the beginning of its controller's end step, it manifests the top card")
            .permanents(P0, &[Permanent::new(WHISPERWOOD).sick()])
            .library(P0, &[Prop::GreenCreature, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Sorcery])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.face_down(Prop::GreenCreature, 1),
                ME.pt(Prop::GreenCreature, 2, 2),
                ME.has(Zone::Library, Card::Forest, 1),
                THEM.has(Zone::Library, Card::Island, 2),
                // A manifested card has no ward, as a cloaked one would: a spell for {W}
                // alone can target it.
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Sorcery),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                ME.has(Zone::Library, Prop::GreenCreature, 1),
            ]),
        // On the opponent's turn, Whisperwood is sacrificed in response to a sweeper. Each
        // face-up nontoken creature that dies manifests once. Whisperwood itself, gone as the
        // cost was paid, the creature it manifested and the token do not.
        Scenario::new(
            "Sacrificed in response to a sweeper, each face-up nontoken creature manifests",
        )
        .interaction(&[WRATH, Card::NestInvader, BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(WHISPERWOOD).sick(),
                Permanent::new(Prop::GreenCreature).sick(),
            ],
        )
        .battlefield(P0, &[Card::Forest, Card::Forest, Card::Mountain])
        .hand(P0, &[Card::NestInvader, BOLT])
        .library(P0, &[Card::Forest, Card::Island, Card::Swamp])
        .hand(P1, &[WRATH, Prop::Sorcery])
        .battlefield(P1, &[Card::Plains; 5])
        .library(P1, &[Card::Island, Card::Island])
        .actions(&[
            ME.casts(Card::NestInvader),
            Resolve,
            Resolve,
            ME.controls(SPAWN, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.face_down(Card::Forest, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(WRATH),
            THEM.answers(DecisionKind::X, Pick::Number { n: 2 }),
            SACRIFICE,
            Resolve,
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.has(Zone::Graveyard, WHISPERWOOD, 1),
            ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ME.has(Zone::Graveyard, Card::NestInvader, 1),
            ME.has(Zone::Graveyard, Card::Forest, 1),
            ME.controls(SPAWN, 0),
            ME.chooses(DecisionKind::TriggerOrder, Prop::GreenCreature),
            stack(2),
            Resolve,
            Resolve,
            ME.face_down(Card::Island, 1),
            ME.face_down(Card::Swamp, 1),
            ME.has_cards(Zone::Library, 0),
            THEM.has(Zone::Library, Card::Island, 1),
            // Manifested, not cloaked: no ward taxes a sorcery that targets one.
            THEM.casts(Prop::Sorcery),
            THEM.targets(Card::Island),
            Resolve,
            ME.has(Zone::Library, Card::Island, 1),
        ]),
        // The granted ability triggers on dying, not on leaving the battlefield another way.
        Scenario::new(
            "A creature with the granted ability that is put into its library does not manifest",
        )
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(WHISPERWOOD).sick(),
                Permanent::new(Prop::GreenCreature).sick(),
            ],
        )
        .battlefield(P0, &[Card::Plains, Card::Mountain])
        .hand(P0, &[Prop::Sorcery, BOLT])
        .library(P0, &[Card::Forest, Card::Island])
        .actions(&[
            SACRIFICE,
            Resolve,
            ME.casts(Prop::Sorcery),
            Resolve,
            ME.has(Zone::Library, Prop::GreenCreature, 1),
            ME.has(Zone::Library, Card::Forest, 1),
            stack(0),
        ]),
        // "Until end of turn": a creature that dies on the next turn does not manifest.
        Scenario::new("The granted ability ends with the turn")
            .interaction(&[WRATH])
            .permanents(
                P0,
                &[
                    Permanent::new(WHISPERWOOD).sick(),
                    Permanent::new(Prop::GreenCreature).sick(),
                ],
            )
            .library(P0, &[Card::Forest, Card::Island])
            .hand(P1, &[WRATH])
            .battlefield(P1, &[Card::Plains; 4])
            .actions(&[
                SACRIFICE,
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(WRATH),
                THEM.answers(DecisionKind::X, Pick::Number { n: 2 }),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                advance_to(2, TurnStep::End),
                ME.has(Zone::Library, Card::Forest, 1),
                ME.has(Zone::Library, Card::Island, 1),
            ]),
        // The set of creatures that gain the trigger is fixed as the ability resolves
        // (ruling of 2014-11-24), so a creature cast afterward dies without manifesting.
        Scenario::new(
            "A creature that enters after the ability resolves does not gain the trigger",
        )
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                WHISPERWOOD,
                Prop::GreenCreature,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Prop::FlashCreature, BOLT, BOLT])
        .library(P0, &[Card::Forest, Card::Island])
        .actions(&[
            SACRIFICE,
            Resolve,
            ME.casts(Prop::FlashCreature),
            Resolve,
            ME.casts(BOLT),
            ME.targets(Prop::FlashCreature),
            Resolve,
            ME.has(Zone::Graveyard, Prop::FlashCreature, 1),
            stack(0),
            ME.casts(BOLT),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            stack(1),
            Resolve,
            ME.face_down(Card::Forest, 1),
        ]),
    ];
}
