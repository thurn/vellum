// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorrow's Path
//! Land
//!
//! {T}: Choose two target blocking creatures controlled by the same opponent. If each of those
//! creatures could block all creatures that the other is blocking, remove both of them from combat.
//! Each one then blocks all creatures the other was blocking.
//! Whenever this land becomes tapped, it deals 2 damage to you and each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorrowsPath
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(
                &TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Blocking,
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )
                .sharing(Quality::Controller),
            )
            .effect(&Effect::Keyword(&KeywordEffect::Combat(
                CombatEffect::SwapWhatTheyBlock(target()),
            ))),
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&Effect::DealDamage {
            to: Recipients::Both(
                Players::You,
                permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
            ),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATH: &str = Card::SorrowsPath;

    pub const SCENARIOS: &[Scenario] = &[
        // The land deals 2 damage to each attacker first, so whichever creature the Bears block dies.
        Scenario::new("Two blockers exchange the attackers they block")
            .interaction(&[Card::CrawWurm, Card::HillGiant, Card::WallOfStone])
            .battlefield(P0, &[PATH, Card::CrawWurm, Card::HillGiant])
            .battlefield(P1, &[Card::WallOfStone, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Card::HillGiant),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Card::HillGiant),
                ME.activates(PATH, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(18),
                ME.has(Zone::Graveyard, Card::CrawWurm, 1),
                ME.controls(Card::HillGiant, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        Scenario::new("Nothing is exchanged if one of the two could not block a flier")
            .interaction(&[Card::CrawWurm, Card::SerraAngel, Card::GiantSpider])
            .battlefield(P0, &[PATH, Card::CrawWurm, Card::SerraAngel])
            .battlefield(P1, &[Card::GiantSpider, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Card::SerraAngel),
                THEM.chooses(DecisionKind::Blocker, Card::GiantSpider),
                THEM.chooses(DecisionKind::BlockTarget, Card::SerraAngel),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                ME.activates(PATH, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Card::CrawWurm, 1),
                ME.has(Zone::Graveyard, Card::SerraAngel, 1),
                THEM.has(Zone::Graveyard, Card::GiantSpider, 1),
            ]),
        // Gang of Elk became blocked once, and Shield Sphere blocks twice.
        Scenario::new("The two block again, and the attackers don't become blocked again")
            .interaction(&[Card::GangOfElk, Card::CrawWurm, Card::ShieldSphere])
            .battlefield(P0, &[PATH, Card::GangOfElk, Card::CrawWurm])
            .battlefield(P1, &[Card::ShieldSphere, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Card::GangOfElk),
                ME.attacks_with(Card::CrawWurm),
                THEM.chooses(DecisionKind::Blocker, Card::ShieldSphere),
                THEM.chooses(DecisionKind::BlockTarget, Card::GangOfElk),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                Resolve,
                Resolve,
                ME.pt(Card::GangOfElk, 7, 6),
                THEM.pt(Card::ShieldSphere, 0, 5),
                ME.activates(PATH, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                Resolve,
                ME.pt(Card::GangOfElk, 7, 6),
                THEM.pt(Card::ShieldSphere, 0, 4),
            ]),
        // The Elk that the Bears blocked dies to the land, so the Wall blocks nothing.
        Scenario::new("A blocker whose counterpart's attackers have left only leaves combat")
            .interaction(&[Card::CrawWurm, Card::WallOfStone])
            .battlefield(P0, &[PATH, Card::CrawWurm, Prop::Vanilla])
            .battlefield(P1, &[Card::WallOfStone, Prop::GreenCreature])
            .actions(&[
                ME.attacks_with(Card::CrawWurm),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.chooses(DecisionKind::BlockTarget, Card::CrawWurm),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::BlockTarget, Prop::Vanilla),
                ME.activates(PATH, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Card::CrawWurm, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.life(20),
            ]),
    ];
}
