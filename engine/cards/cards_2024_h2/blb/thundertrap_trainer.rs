// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundertrap Trainer {1}{U}
//! Creature — Otter Wizard, 1/2
//!
//! Offspring {4} (You may pay an additional {4} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature enters, look at the top four cards of your library. You may reveal a
//! noncreature, nonland card from among them and put it into your hand. Put the rest on the bottom
//! of your library in a random order.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThundertrapTrainer
    .abilities(&[
        Ability::offspring(),
        when_enters(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Not(&Filter::Types(
                Types::CREATURE.union(Types::LAND),
            )))),
            LibraryOrder::Random,
        )),
    ])
    .casting(&[CastingOption::Offspring(ManaCost::generic(4))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAINER: &str = Card::ThundertrapTrainer;

    /// Eight lands: no card among the top four qualifies, so nothing is asked.
    const LANDS: &[&str] = &[Card::Plains; 8];

    const WITH_OFFSPRING: Action = Action::Cast {
        player: P0,
        card: TRAINER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Counterspell and Oust qualify among the top four; the Trainer takes Oust. Portable
        // Hole, fifth, would qualify too, but the Trainer looks at four.
        Scenario::new("Thundertrap Trainer takes a spell")
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 2])
            .library(
                P0,
                &[
                    Card::Plains,
                    Prop::Instant,
                    Prop::Flier,
                    Card::Oust,
                    Prop::Artifact,
                ],
            )
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(TRAINER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Card::Oust),
                ME.has(Zone::Hand, Card::Oust, 1),
                ME.has_cards(Zone::Library, 4),
                // The fifth card, below the four, is on top now.
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        // Offspring paid: two enters triggers, ordered by their controller; the 1/1 token copy
        // has the look of its own, but not offspring's.
        Scenario::new("Thundertrap Trainer with offspring")
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 6])
            .library(P0, LANDS)
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, TRAINER),
                stack(2),
                Resolve,
                Resolve,
                // The token's own enters trigger, if offspring's resolved last; otherwise the look.
                Resolve,
                stack(0),
                ME.token_pt(TRAINER, 1, 1),
                ME.pt(TRAINER, 1, 2),
                ME.has_cards(Zone::Library, 8),
                ME.has_cards(Zone::Hand, 0),
                advance_to(1, TurnStep::End),
            ]),
        Scenario::new("Offspring copies what the Trainer became before the trigger resolved")
            .interaction(&[Card::WingsOfVelisVel, Card::Shapesharer])
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 6])
            .library(P0, LANDS)
            .hand(P1, &[Card::WingsOfVelisVel])
            .battlefield(P1, &[Card::Island; 8])
            .permanents(
                P1,
                &[
                    Permanent::new(Card::Shapesharer),
                    Permanent::new(Prop::Flier),
                ],
            )
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, TRAINER),
                THEM.casts(Card::WingsOfVelisVel),
                THEM.targets(TRAINER),
                Resolve,
                ME.has_subtype(TRAINER, Subtype::Shapeshifter, true),
                ME.passes(),
                THEM.activates(Card::Shapesharer, 0),
                THEM.targets(TRAINER),
                THEM.targets(Prop::Flier),
                Resolve,
                Resolve,
                Resolve,
                // Wings sets the original's base stats. The token copies the flier as a 1/1.
                ME.pt(Prop::Flier, 4, 4),
                ME.token_pt(Prop::Flier, 1, 1),
                stack(0),
            ]),
        Scenario::new("Countering the Trainer stops offspring")
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 6])
            .hand(P1, &[Prop::Instant])
            .battlefield(P1, &[Card::Island; 2])
            .actions(&[
                WITH_OFFSPRING,
                THEM.casts(Prop::Instant),
                stack(0),
                ME.has(Zone::Graveyard, TRAINER, 1),
                ME.controls(TRAINER, 0),
            ]),
        Scenario::new("Dress Down stops offspring and the Trainer's own enters trigger")
            .interaction(&[Card::DressDown])
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(P1, &[Card::DressDown])
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                stack(0),
                ME.controls(TRAINER, 1),
                ME.tapped(Card::Island, 6),
            ]),
        Scenario::new("Returning the Trainer to hand leaves offspring on the stack")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[TRAINER, Card::Unsummon])
            .battlefield(P0, &[Card::Island; 7])
            .library(P0, LANDS)
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, TRAINER),
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, TRAINER, 1),
                stack(2),
                Resolve,
                Resolve,
                Resolve,
                ME.token_pt(TRAINER, 1, 1),
                stack(0),
            ]),
        Scenario::new("The offspring copy ignores Giant Growth on the Trainer")
            .interaction(&[Card::GiantGrowth])
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 6])
            .hand(P1, &[Card::GiantGrowth, Card::GiantGrowth])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .library(P0, LANDS)
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, TRAINER),
                THEM.casts(Card::GiantGrowth),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.pt(TRAINER, 4, 5),
                ME.token_pt(TRAINER, 1, 1),
            ]),
        Scenario::new("Crystal Rod triggers for the Trainer spell but not its offspring")
            .interaction(&[Card::CrystalRod])
            .hand(P0, &[TRAINER])
            .battlefield(P0, &[Card::Island; 10])
            .battlefield(P1, &[Card::CrystalRod, Card::Island, Card::Island])
            .library(P0, LANDS)
            .actions(&[
                // Enough mana for two offspring payments, but only the plain and paid casts.
                ME.deciding(DecisionKind::Priority, 3),
                WITH_OFFSPRING,
                stack(2),
                Resolve,
                THEM.yes(),
                THEM.life(21),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, TRAINER),
                Resolve,
                Resolve,
                Resolve,
                stack(0),
                ME.controls(TRAINER, 2),
                ME.tapped(Card::Island, 6),
            ]),
    ];
}
