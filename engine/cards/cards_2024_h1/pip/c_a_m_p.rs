// Generated from the card store by `just card header`: notes go below the end marker.
//! C.A.M.P. {3}
//! Artifact — Fortification
//!
//! Whenever fortified land is tapped for mana, put a +1/+1 counter on target creature you control.
//! If that creature shares a color with the mana that land produced, create a Junk token. (It's an
//! artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that
//! card this turn. Activate only as a sorcery.")
//! Fortify {3} ({3}: Attach to target land you control. Fortify only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef =
    Printed::CAMP
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::tapped_for_mana(vellum_card::Subject::AttachedTo, Players::EachPlayer)
                },
            )
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    Condition::SharesProducedColor(target()),
                    &create_tokens(you(), &JUNK, 1),
                ),
            ])),
            Ability::fortify(mana("{3}")),
        ])
        .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
        .card()
        .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const CAMP: &str = Card::CAMP;
    const GOBLIN: &str = Card::GoblinPiker;
    const BEARS: &str = Prop::GreenCreature;
    const BOLT: &str = Card::LightningBolt;

    const fn fortified(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT])
            .hand(P0, &[BOLT])
            .battlefield(
                P0,
                &[
                    CAMP,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    GOBLIN,
                    BEARS,
                ],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        fortified("a creature sharing a color with the mana makes C.A.M.P. create Junk").actions(
            &[
                ME.activates(CAMP, 1),
                ME.targets(Card::Mountain),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.targets(GOBLIN),
                Resolve,
                ME.counters(GOBLIN, CounterKind::PlusOne, 1),
                ME.controls(JUNK_TOKEN, 1),
            ],
        ),
        fortified("a creature of another color gets the counter and no Junk").actions(&[
            ME.activates(CAMP, 1),
            ME.targets(Card::Mountain),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.controls(JUNK_TOKEN, 0),
        ]),
        Scenario::new("mana an Aura adds to the fortified land isn't mana the land produced")
            .interaction(&[BOLT, Card::WildGrowth])
            .hand(P0, &[Card::WildGrowth, BOLT])
            .battlefield(
                P0,
                &[
                    CAMP,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    BEARS,
                    GOBLIN,
                ],
            )
            .actions(&[
                ME.activates(CAMP, 1),
                ME.targets(Card::Mountain),
                Resolve,
                ME.casts(Card::WildGrowth),
                ME.targets(Card::Mountain),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.targets(BEARS),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                ME.controls(JUNK_TOKEN, 0),
            ]),
        Scenario::new("either color of a land that makes two counts for C.A.M.P.")
            .interaction(&[BOLT, Card::BorosGarrison])
            .hand(P0, &[BOLT])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
            .battlefield(
                P0,
                &[
                    CAMP,
                    Card::BorosGarrison,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Prop::Flier,
                ],
            )
            .actions(&[
                ME.activates(CAMP, 1),
                ME.targets(Card::BorosGarrison),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.counters(Prop::Flier, CounterKind::PlusOne, 1),
                ME.controls(JUNK_TOKEN, 1),
            ]),
        Scenario::new("mana from a stolen fortified land still pays C.A.M.P.'s controller")
            .interaction(&[BOLT, Card::BorosGarrison, Card::ZealousConscripts])
            .hand(P1, &[Card::ZealousConscripts, BOLT])
            .library(P0, &[Card::Forest; 3])
            .library(P1, &[Card::Forest; 3])
            .battlefield(
                P0,
                &[
                    CAMP,
                    Card::BorosGarrison,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    GOBLIN,
                    BEARS,
                ],
            )
            .battlefield(P1, &[Card::Mountain; 5])
            .actions(&[
                ME.activates(CAMP, 1),
                ME.targets(Card::BorosGarrison),
                Resolve,
                ME.passes(),
                THEM.passes(),
                THEM.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ZealousConscripts),
                Resolve,
                THEM.targets(Card::BorosGarrison),
                Resolve,
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.targets(GOBLIN),
                Resolve,
                ME.counters(GOBLIN, CounterKind::PlusOne, 1),
                ME.controls(JUNK_TOKEN, 1),
            ]),
    ];
}
