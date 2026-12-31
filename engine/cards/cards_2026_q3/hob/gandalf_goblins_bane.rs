// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Goblins' Bane {2}{R}
//! Legendary Creature — Avatar Wizard, 2/3
//!
//! Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of turn and deals 1 damage
//! to each opponent.
//!
//! Flameshape {1}{R}
//! Sorcery — Adventure
//!
//! Look at the top two cards of your library and exile them face down. For as long as they remain
//! exiled, you may play them if you control a Wizard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WIZARD: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Wizard),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::GandalfGoblinsBane,
    PrintedShape::GandalfGoblinsBane,
    &[
        Printed::GandalfGoblinsBane.abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            deal_damage_to(each_opponent(), 1),
        ]))]),
        Printed::Flameshape.abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::You, 2),
                    viewer: you(),
                },
            )),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().only_if(&WIZARD),
            ),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a card shred memory returns to exile is no longer gandalf's to cast")
            .interaction(&[
                "Goblin Electromancer",
                "Shred Memory",
                "Lightning Bolt",
                "Shock",
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Island",
                    "Swamp",
                    "Swamp",
                    "Goblin Electromancer",
                ],
            )
            .hand(P0, &["Gandalf, Goblins' Bane", "Shred Memory"])
            .library(P0, &["Lightning Bolt", "Shock"])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::Cast {
                    player: P0,
                    card: "Gandalf, Goblins' Bane",
                    face: FaceIx::BACK,
                    costs: Castings::NONE,
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 0,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Shock",
                    available: true,
                }),
                Action::cast(P0, "Shock"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::cast(P0, "Shred Memory"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Shock",
                    available: false,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Lightning Bolt",
                    available: true,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
            ]),
        Scenario::new("gandalf lets the exiled spells be cast only while a wizard is around")
            .interaction(&["Goblin Electromancer", "Murder", "Lightning Bolt", "Shock"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                    "Island",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Goblin Electromancer",
                ],
            )
            .hand(
                P0,
                &["Goblin Electromancer", "Murder", "Gandalf, Goblins' Bane"],
            )
            .library(P0, &["Lightning Bolt", "Shock"])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::Cast {
                    player: P0,
                    card: "Gandalf, Goblins' Bane",
                    face: FaceIx::BACK,
                    costs: Castings::NONE,
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 0,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Shock",
                    available: true,
                }),
                Action::cast(P0, "Shock"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Shock"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::cast(P0, "Murder"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Goblin Electromancer",
                    count: 0,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Lightning Bolt",
                    available: false,
                }),
                Action::cast(P0, "Goblin Electromancer"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Goblin Electromancer",
                    count: 1,
                }),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Exile,
                    card: "Lightning Bolt",
                    available: true,
                }),
                Action::cast(P0, "Lightning Bolt"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Lightning Bolt"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
            ]),
    ];
}
