// Generated from the card store by `just card header`: notes go below the end marker.
//! Panglacial Wurm {5}{G}{G}
//! Creature — Wurm, 9/5
//!
//! Trample
//! While you're searching your library, you may cast this card from your library.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanglacialWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::cast_while_searching()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WURM: &str = Card::PanglacialWurm;
    const MAGE: &str = Card::TrinketMage;
    const WINDS: &str = Card::WindsOfAbandon;
    const ARTIFACT: &str = Prop::Artifact;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    const PLAINS: &str = Card::Plains;
    const WILDS: &str = Card::EvolvingWilds;
    const GOLEM: &str = Card::LodestoneGolem;
    const FIST: &str = Card::FistOfSuns;
    const CHORUS: &str = Card::ChorusOfTheConclave;
    const HERIGAST: &str = Card::HerigastEruptingNullkite;
    const EIRDU: &str = Card::EirduCarrierOfDawn;
    const SELVALA: &str = Card::SelvalaExplorerReturned;

    const fn cast_during_search(player: Player) -> Action {
        cast_for(player, Castings::NONE)
    }

    const fn cast_for(player: Player, costs: Castings) -> Action {
        player.answers(
            DecisionKind::ChooseUpTo,
            Pick::Cast {
                card: WURM,
                face: FaceIx::FRONT,
                costs,
            },
        )
    }

    /// Evolving Wilds costs no mana, so every land is left to pay for the Wurm.
    const fn wilds_search(name: &'static str) -> Scenario {
        Scenario::new(name).library(P0, &[WURM, PLAINS, FOREST])
    }

    const CRACK_WILDS: Action = ME.activates(WILDS, 0);

    const fn mage_search(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[MAGE])
            .hand(P0, &[MAGE])
            .library(P0, &[ARTIFACT, WURM, PLAINS, FOREST])
    }

    const CAST_MAGE: Action = ME.casts(MAGE);
    const LANDS: &[&str] = &[
        ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
    ];

    const fn wurm_on_stack(player: Player, depth: u16) -> Action {
        Action::assert(Assertion::StackObject {
            depth,
            name: WURM,
            spell: true,
            controller: player.seat(),
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        mage_search("Cast the Wurm, then find an artifact")
            .battlefield(P0, LANDS)
            .actions(&[
                CAST_MAGE,
                Resolve,
                Resolve,
                ME.yes(),
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                cast_during_search(ME),
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(ARTIFACT),
                ME.has(Zone::Hand, ARTIFACT, 1),
                ME.has(Zone::Library, WURM, 0),
                wurm_on_stack(ME, 0),
                ME.tapped(FOREST, 7),
                Resolve,
                ME.has(Zone::Battlefield, WURM, 1),
            ]),
        mage_search("Cast the Wurm, then find nothing")
            .battlefield(P0, LANDS)
            .actions(&[
                CAST_MAGE,
                Resolve,
                Resolve,
                ME.yes(),
                cast_during_search(ME),
                ME.done_picking(),
                ME.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Library, 3),
                wurm_on_stack(ME, 0),
                Resolve,
                ME.has(Zone::Battlefield, WURM, 1),
            ]),
        mage_search("Six mana cannot cast the Wurm during the search")
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .actions(&[
                CAST_MAGE,
                Resolve,
                Resolve,
                ME.yes(),
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(ARTIFACT),
                ME.has(Zone::Hand, ARTIFACT, 1),
                ME.has(Zone::Library, WURM, 1),
            ]),
        Scenario::new("Cast the Wurm while searching for an opponent's spell")
            .interaction(&[WINDS])
            .hand(P0, &[WINDS])
            .battlefield(P0, &[PLAINS; 2])
            .battlefield(
                P1,
                &[
                    Prop::Flier,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .library(P1, &[WURM, ISLAND, PLAINS])
            .actions(&[
                ME.casts(WINDS),
                Resolve,
                THEM.deciding(DecisionKind::ChooseUpTo, 4),
                cast_during_search(THEM),
                THEM.picks_up_to(ISLAND),
                ME.has(Zone::Graveyard, WINDS, 1),
                THEM.has(Zone::Battlefield, ISLAND, 1),
                wurm_on_stack(THEM, 0),
                Resolve,
                THEM.has(Zone::Battlefield, WURM, 1),
            ]),
        mage_search("Cast two Wurms in a search with no artifact to find")
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                    FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .library(P0, &[WURM, PLAINS, WURM, FOREST])
            .actions(&[
                CAST_MAGE,
                Resolve,
                Resolve,
                ME.yes(),
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                cast_during_search(ME),
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                cast_during_search(ME),
                wurm_on_stack(ME, 0),
                wurm_on_stack(ME, 1),
                ME.has_cards(Zone::Library, 2),
                Resolve,
                Resolve,
                ME.has(Zone::Battlefield, WURM, 2),
            ]),
        wilds_search("A cost increase counts toward casting the Wurm during a search")
            .interaction(&[WILDS, GOLEM])
            .battlefield(
                P0,
                &[
                    WILDS, GOLEM, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                cast_during_search(ME),
                ME.picks_up_to(PLAINS),
                ME.tapped(FOREST, 8),
                Resolve,
                ME.controls(WURM, 1),
            ]),
        wilds_search("Seven mana cannot cast a Wurm that costs one more during the search")
            .interaction(&[WILDS, GOLEM])
            .battlefield(
                P0,
                &[
                    WILDS, GOLEM, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(PLAINS),
                ME.has(Zone::Library, WURM, 1),
            ]),
        // Five lands can't pay {5}{G}{G}, so the one cast offered is for the alternative cost.
        wilds_search("Cast the Wurm during a search for an alternative cost")
            .interaction(&[WILDS, FIST])
            .battlefield(
                P0,
                &[
                    WILDS,
                    FIST,
                    PLAINS,
                    ISLAND,
                    Card::Swamp,
                    Card::Mountain,
                    FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 4),
                cast_for(ME, Castings::NONE.with_keyed(2)),
                ME.picks_up_to(FOREST),
                ME.tapped(ISLAND, 1),
                ME.tapped(Card::Swamp, 1),
                ME.tapped(Card::Mountain, 1),
                Resolve,
                ME.controls(WURM, 1),
            ]),
        wilds_search("Pay an optional additional cost for the Wurm during a search")
            .interaction(&[WILDS, CHORUS])
            .battlefield(
                P0,
                &[
                    WILDS, CHORUS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                    FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                cast_during_search(ME),
                ME.chooses_number(2),
                ME.picks_up_to(PLAINS),
                ME.tapped(FOREST, 9),
                Resolve,
                ME.counters(WURM, CounterKind::PlusOne, 2),
            ]),
        wilds_search("Sacrifice a creature to cast the Wurm with emerge during a search")
            .interaction(&[WILDS, HERIGAST])
            .battlefield(
                P0,
                &[
                    WILDS,
                    HERIGAST,
                    Prop::Vanilla,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                cast_for(ME, Castings::NONE.with_emerge()),
                ME.picks(Prop::Vanilla),
                ME.picks_up_to(PLAINS),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                // Its mana value of 2 comes off the emerge cost of {5}{G}{G}.
                ME.tapped(FOREST, 5),
                Resolve,
                ME.controls(WURM, 1),
            ]),
        wilds_search("Creatures convoke the Wurm during a search")
            .interaction(&[WILDS, EIRDU])
            .battlefield(
                P0,
                &[
                    WILDS,
                    EIRDU,
                    Prop::GreenCreature,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .actions(&[
                CRACK_WILDS,
                Resolve,
                cast_during_search(ME),
                ME.chooses(DecisionKind::ManaPayment, Prop::GreenCreature),
                ME.picks_up_to(PLAINS),
                ME.tapped(FOREST, 5),
                ME.tapped(EIRDU, 1),
                ME.tapped(Prop::GreenCreature, 1),
                Resolve,
                ME.controls(WURM, 1),
            ]),
        // Parley draws cards, so it is no mana ability (see CR 605.1a) and can't be activated
        // to pay for the Wurm.
        wilds_search("Selvala cannot help pay for the Wurm during the search")
            .interaction(&[WILDS, SELVALA])
            .battlefield(
                P0,
                &[
                    WILDS, SELVALA, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .library(P1, &[Prop::Vanilla, PLAINS])
            .actions(&[
                CRACK_WILDS,
                Resolve,
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(PLAINS),
                ME.tapped(SELVALA, 0),
                ME.has(Zone::Library, WURM, 1),
            ]),
        Scenario::new("Mana Selvala made before the search pays for the Wurm")
            .interaction(&[WILDS, SELVALA])
            .battlefield(
                P0,
                &[WILDS, SELVALA, FOREST, FOREST, FOREST, FOREST, FOREST],
            )
            .library(P0, &[Prop::Vanilla, WURM, PLAINS, FOREST])
            .library(P1, &[Prop::Vanilla, PLAINS])
            .actions(&[
                CRACK_WILDS,
                ME.activates(SELVALA, 0),
                Resolve,
                ME.mana(ManaColor::Green, 2),
                Resolve,
                cast_during_search(ME),
                ME.picks_up_to(PLAINS),
                ME.tapped(FOREST, 5),
                ME.mana(ManaColor::Green, 0),
                Resolve,
                ME.controls(WURM, 1),
            ]),
        Scenario::new("The Wurm tramples over a blocker")
            .battlefield(P0, &[WURM])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WURM),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(12),
            ]),
    ];
}
