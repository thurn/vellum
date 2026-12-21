// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Boost {1}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Target creature gets +2/+2 and gains flying until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialBoost
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOOST: &str = Card::AerialBoost;

    pub const SCENARIOS: &[Scenario] = &[
        // Convoke is not an alternative cost, so it can pay for Aerial Boost cast via flashback.
        Scenario::new("Aerial Boost can be convoked when cast with flashback")
            .interaction(&[Card::SnapcasterMage])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Prop::GreenWhiteCreature,
                    Prop::ColorlessCreature,
                ],
            )
            .hand(P0, &[Card::SnapcasterMage, Card::Plains])
            .graveyard(P0, &[BOOST])
            .actions(&[
                ME.casts(Card::SnapcasterMage),
                Resolve,
                Resolve,
                ME.casts(BOOST),
                ME.targets(Card::SnapcasterMage),
                ME.chooses(DecisionKind::ManaPayment, Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::ManaPayment, Prop::ColorlessCreature),
                Resolve,
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.tapped(Prop::ColorlessCreature, 1),
                ME.pt(Card::SnapcasterMage, 4, 3),
                ME.has(Zone::Exile, BOOST, 1),
            ]),
        // A multicolored creature tapped for convoke can pay for one of its colors or for {1}.
        Scenario::new("A multicolored creature can convoke white mana for Aerial Boost")
            .battlefield(P0, &[Card::Forest, Prop::GreenWhiteCreature])
            .hand(P0, &[BOOST])
            .actions(&[
                ME.casts(BOOST),
                Resolve,
                ME.tapped(Card::Forest, 1),
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.pt(Prop::GreenWhiteCreature, 5, 5),
            ]),
        // A creature that entered this turn can still be tapped for convoke.
        Scenario::new("A creature that entered this turn can convoke Aerial Boost")
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Forest),
                    Permanent::new(Prop::GreenWhiteCreature).sick(),
                ],
            )
            .hand(P0, &[BOOST])
            .actions(&[
                ME.casts(BOOST),
                Resolve,
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.pt(Prop::GreenWhiteCreature, 5, 5),
            ]),
        // Cost increases apply before convoke (so three creatures pay Thalia's {2}{W} total), and
        // convoke does not change Aerial Boost's mana value of 2 (so Spell Snare counters it).
        Scenario::new("Convoke pays Thalia's tax on Aerial Boost while its mana value stays 2")
            .interaction(&[Card::ThaliaGuardianOfThraben, Card::SpellSnare])
            .battlefield(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Prop::ColorlessCreature,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[BOOST])
            .battlefield(
                P1,
                &[Card::ThaliaGuardianOfThraben, Card::Island, Card::Island],
            )
            .hand(P1, &[Card::SpellSnare])
            .actions(&[
                ME.casts(BOOST),
                ME.targets(Prop::Vanilla),
                ME.chooses(DecisionKind::ManaPayment, Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::ManaPayment, Prop::ColorlessCreature),
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.tapped(Prop::ColorlessCreature, 1),
                ME.tapped(Prop::Vanilla, 1),
                THEM.casts(Card::SpellSnare),
                ME.has(Zone::Graveyard, BOOST, 1),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        // Tapping a creature for its own mana ability taps it before costs are paid, so it cannot
        // also be tapped for convoke.
        Scenario::new("A creature cannot both tap for mana and convoke Aerial Boost")
            .interaction(&[Card::NobleHierarch])
            .battlefield(P0, &[Card::NobleHierarch])
            .hand(P0, &[BOOST, Prop::Artifact])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        // Sacrificing a creature to activate a mana ability removes it before costs are paid, so
        // it cannot also be tapped for convoke.
        Scenario::new("A creature sacrificed for mana cannot also convoke Aerial Boost")
            .interaction(&[Card::PhyrexianAltar])
            .battlefield(P0, &[Card::PhyrexianAltar, Prop::GreenWhiteCreature])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[BOOST])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        // Tapping a blocking creature for convoke does not remove it from combat.
        Scenario::new("Tapping a blocking creature to convoke Aerial Boost keeps it blocking")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P0, &[Card::Forest, Prop::GreenWhiteCreature])
            .hand(P0, &[BOOST])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                ME.casts(BOOST),
                ME.targets(Prop::GreenWhiteCreature),
                ME.tapped(Prop::GreenWhiteCreature, 1),
                ME.pt(Prop::GreenWhiteCreature, 5, 5),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.controls(Prop::Vanilla, 0),
                ME.controls(Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
