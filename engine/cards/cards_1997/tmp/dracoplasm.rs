// Generated from the card store by `just card header`: notes go below the end marker.
//! Dracoplasm {U}{R}
//! Creature — Shapeshifter, 0/0
//!
//! Flying
//! As this creature enters, sacrifice any number of creatures. This creature's power becomes the
//! total power of those creatures and its toughness becomes their total toughness.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dracoplasm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::sacrifice_for_size_as_enters(&Filter::Types(
            Types::CREATURE,
        ))),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRACOPLASM: &str = Card::Dracoplasm;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    const fn casting(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[DRACOPLASM])
            .battlefield(P0, &[Card::Island, Card::Mountain, BEARS, GIANT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        casting("Dracoplasm has the total size of the creatures sacrificed").actions(&[
            ME.casts(DRACOPLASM),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(GIANT),
            ME.pt(DRACOPLASM, 5, 5),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
        casting("Dracoplasm that takes no creature dies").actions(&[
            ME.casts(DRACOPLASM),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Graveyard, DRACOPLASM, 1),
            ME.controls(BEARS, 1),
            ME.controls(GIANT, 1),
        ]),
        // "Total power" adds a power of -1 (see CR 107.1b).
        casting("a creature with negative power lowers Dracoplasm's power")
            .interaction(&[Card::CharRumbler])
            .battlefield(
                P0,
                &[Card::Island, Card::Mountain, GIANT, Card::CharRumbler],
            )
            .actions(&[
                ME.casts(DRACOPLASM),
                Resolve,
                ME.picks_up_to(GIANT),
                ME.picks_up_to(Card::CharRumbler),
                ME.pt(DRACOPLASM, 2, 6),
            ]),
        // An "as this enters" ability that sets power and toughness changes the copiable values (see
        // CR 707.2).
        casting("a creature that becomes a copy of Dracoplasm has its size")
            .interaction(&[Card::Cytoshape])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Mountain,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    BEARS,
                    GIANT,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[DRACOPLASM, Card::Cytoshape])
            .actions(&[
                ME.casts(DRACOPLASM),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(GIANT),
                ME.done_picking(),
                ME.casts(Card::Cytoshape),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.picks(DRACOPLASM),
                ME.controls(DRACOPLASM, 2),
                ME.pt(DRACOPLASM, 5, 5),
            ]),
        // A permanent that enters as a copy makes the choice for itself.
        Scenario::new("Clone of Dracoplasm takes the size of what it sacrifices")
            .interaction(&[Card::Clone])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    BEARS,
                    GIANT,
                ],
            )
            .hand(P0, &[DRACOPLASM, Card::Clone])
            .actions(&[
                ME.casts(DRACOPLASM),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.done_picking(),
                ME.pt(DRACOPLASM, 2, 2),
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(DRACOPLASM),
                ME.picks_up_to(DRACOPLASM),
                ME.picks_up_to(GIANT),
                ME.controls(DRACOPLASM, 1),
                ME.pt(DRACOPLASM, 5, 5),
            ]),
        // What the ability set stays set once the ability is gone.
        casting("Dracoplasm that loses its abilities keeps its size")
            .interaction(&[Card::DressDown])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    BEARS,
                ],
            )
            .hand(P0, &[DRACOPLASM, Card::DressDown])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(DRACOPLASM),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.casts(Card::DressDown),
                Resolve,
                ME.pt(DRACOPLASM, 2, 2),
            ]),
        Scenario::new("Dracoplasm takes the size of the creature sacrificed as it enters")
            .interaction(&[Card::ElvishMystic, Card::VolcanicIsland])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::CrawWurm,
                    Card::ElvishMystic,
                ],
            )
            .hand(P0, &[Card::Dracoplasm])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Dracoplasm),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::CrawWurm),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::ElvishMystic),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::CrawWurm),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ElvishMystic),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::Dracoplasm,
                    token: false,
                    power: 7,
                    toughness: 5,
                }),
            ]),
    ];
}
