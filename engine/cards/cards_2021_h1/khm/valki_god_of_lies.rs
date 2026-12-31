// Generated from the card store by `just card header`: notes go below the end marker.
//! Valki, God of Lies {1}{B}
//! Legendary Creature — God, 2/1
//!
//! When Valki enters, each opponent reveals their hand. For each opponent, exile a creature card
//! they revealed this way until Valki leaves the battlefield.
//! {X}: Choose a creature card exiled with Valki with mana value X. Valki becomes a copy of that
//! card.
//!
//! Tibalt, Cosmic Impostor {5}{B}{R}
//! Legendary Planeswalker — Tibalt, loyalty 5
//!
//! As Tibalt enters, you get an emblem with "You may play cards exiled with Tibalt, Cosmic
//! Impostor, and you may spend mana as though it were mana of any color to cast those spells."
//! +2: Exile the top card of each player's library.
//! −3: Exile target artifact or creature.
//! −8: Exile all graveyards. Add {R}{R}{R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ValkiGodOfLies,
    PrintedShape::ValkiGodOfLies,
    &[
        Printed::ValkiGodOfLies.abilities(&[
            when_enters(&sequence(&[
                reveal(hand_of(&each_opponent())),
                // The cards chosen, one from each hand, are exiled together.
                for_each_player(
                    each_opponent(),
                    &choose(
                        you(),
                        cards_in(Zone::Hand, &that_player(), creature()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                ),
                exile_until_this_leaves(those()),
            ])),
            Ability::activated(Cost::mana(mana("{X}"))).effect(&sequence(&[
                choose(
                    you(),
                    matching(
                        &exiled_with_this(),
                        Filter::All(&[
                            creature(),
                            Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                become_copy(this(), those(), Duration::Indefinite),
            ])),
        ]),
        Printed::TibaltCosmicImpostor.abilities(&[
            // Cards exiled with this Tibalt alone, and still after he leaves the battlefield
            // (ruling of 2021-02-05).
            Ability::replacing(&Replacement::this_enters(Rewrite::Also))
                .effect(&get_emblem(you(), &EMBLEM)),
            Ability::activated(Cost::loyalty(2))
                .effect(&exile_linked(top_of_library(&Players::EachPlayer, 1))),
            Ability::activated(Cost::loyalty(-3))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                ))
                .effect(&exile_linked(target())),
            Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
                exile_linked(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Any,
                }),
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)),
            ])),
        ]),
    ],
)
.creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Tibalt, Cosmic Impostor Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::PlayExiledWithThis,
        when: When::AsUsual,
    })])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("test-copy-asclonefromcard-valkigodoflies")
            .titled("Valki becomes a copy of the front face of a modal double-faced card it exiled")
            .interaction(&["Birgi, God of Storytelling"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp"])
            .hand(P0, &["Valki, God of Lies"])
            .library(P0, &["Island"; 20])
            .hand(P1, &["Birgi, God of Storytelling"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Valki, God of Lies"),
                Action::pass(P0),
                Action::activate(P0, "Valki, God of Lies", 1),
                Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Valki, God of Lies",
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Birgi, God of Storytelling",
                    count: 1,
                }),
            ]),
        Scenario::new("test-cascade-valkigodoflies")
            .titled("cascade may cast a modal double-faced card by its cheaper front face")
            .interaction(&["Bloodbraid Elf"])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &["Mountain", "Mountain", "Mountain", "Forest"])
            .hand(P0, &["Bloodbraid Elf"])
            .library(
                P0,
                &["Island", "Island", "Valki, God of Lies", "Swamp", "Swamp"],
            )
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Bloodbraid Elf"),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Valki, God of Lies",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Valki, God of Lies",
                    count: 1,
                }),
            ]),
    ];
}
