// Generated from the card store by `just card header`: notes go below the end marker.
//! Esika, God of the Tree {1}{G}{G}
//! Legendary Creature — God, 1/4
//!
//! Vigilance
//! {T}: Add one mana of any color.
//! Other legendary creatures you control have vigilance and "{T}: Add one mana of any color."
//!
//! The Prismatic Bridge {W}{U}{B}{R}{G}
//! Legendary Enchantment
//!
//! At the beginning of your upkeep, reveal cards from the top of your library until you reveal a
//! creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread e6ab84440769, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EsikaGodOfTheTree,
    PrintedShape::EsikaGodOfTheTree,
    &[
        Printed::EsikaGodOfTheTree
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::tap_for_mana(ManaSet::any_color(1)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]))),
                    condition: None,
                    modifications: &[
                        Modification::AddKeywords(Keywords::VIGILANCE),
                        Modification::grant(0),
                    ],
                }),
            ])
            .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))]),
        Printed::ThePrismaticBridge
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &reveal_until_then(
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
                ),
            ])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("test-manavalue-mdfc-targetingwithmanavaluefilter-frontside")
.titled("Eliminate reads the mana value of Esika's front face on the battlefield")
.interaction(&["Eliminate"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Forest", "Forest", "Forest"])
    .hand(P0, &["Esika, God of the Tree"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Swamp", "Swamp"])
    .hand(P1, &["Eliminate"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Esika, God of the Tree"),
        Action::cast(P1, "Eliminate"),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Controls { player: P0, card: "Esika, God of the Tree", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some("Esika, God of the Tree"), count: 1 }),
    ]),
Scenario::new("test-single-moonmist-musttransformalldfc")
.titled("Moonmist transforms every double-faced Human, including The Prismatic Bridge made a creature")
.interaction(&["Arcane Adaptation", "Moonmist", "Opalescence", "Reckless Waif"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Plains", "Island", "Swamp", "Mountain", "Forest", "Island", "Island", "Island", "Forest", "Forest", "Opalescence", "Reckless Waif"])
    .hand(P0, &["Esika, God of the Tree", "Arcane Adaptation", "Moonmist"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Plains", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Island", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Swamp", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Forest", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::Cast { player: P0, card: "Esika, God of the Tree", face: FaceIx::BACK, costs: Castings::NONE },
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Island", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Island", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Island", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Arcane Adaptation"),
        Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::answer(P0, DecisionKind::ChooseObject, Pick::Named { name: "Human" }),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "The Prismatic Bridge", count: 1 }),
        Action::assert(Assertion::Creature { player: P0, card: "The Prismatic Bridge", creature: true }),
        Action::assert(Assertion::Subtype { player: P0, card: "The Prismatic Bridge", subtype: vellum_card::Subtype::Human, has: true }),
        Action::assert(Assertion::Pt { player: P0, card: "The Prismatic Bridge", token: false, power: 5, toughness: 5 }),
        Action::activate(P0, "Forest", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Forest", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Moonmist"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Merciless Predator", count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: "Reckless Waif", count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: "Esika, God of the Tree", count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: "The Prismatic Bridge", count: 0 }),
        Action::assert(Assertion::Pt { player: P0, card: "Esika, God of the Tree", token: false, power: 1, toughness: 4 }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
    ]),
];
}
