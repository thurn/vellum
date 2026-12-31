// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusted Forcemage {2}{G}
//! Creature — Human Shaman, 2/2
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, each of those creatures gets +1/+1.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustedForcemage
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Trusted Forcemage and Geist Trappers pair once and both get Forcemage's +1/+1")
            .interaction(&[Card::GeistTrappers])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[Card::TrustedForcemage, Card::GeistTrappers])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::TrustedForcemage),
                Action::cast(P0, Card::GeistTrappers),
                Action::choose(P0, DecisionKind::TriggerOrder, Card::GeistTrappers),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::GeistTrappers),
                Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
                Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
                Action::assert(Assertion::Pt { player: P0, card: Card::GeistTrappers, token: false, power: 4, toughness: 6 }),
            ]),
        Scenario::new("Trusted Forcemage stays unpaired after Act of Treason gives it back")
            .interaction(&[Card::ActOfTreason, Card::EliteVanguard])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::EliteVanguard, Card::Forest, Card::Forest, Card::Forest])
    .hand(P0, &[Card::TrustedForcemage])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
    .hand(P1, &[Card::ActOfTreason])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::TrustedForcemage),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::EliteVanguard),
Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P1, Card::ActOfTreason),
        Action::choose(P1, DecisionKind::Target, Card::TrustedForcemage),
        Action::pass(P1),
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::pass(P1),
        Action::AdvanceTo { turn: 3, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: Card::TrustedForcemage, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::EliteVanguard, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::EliteVanguard, token: false, power: 2, toughness: 1 }),
    ]),
        Scenario::new("Insurrection taking both paired creatures still unpairs Trusted Forcemage")
            .interaction(&[Card::Insurrection, Card::EliteVanguard])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::EliteVanguard, Card::Forest, Card::Forest, Card::Forest])
    .hand(P0, &[Card::TrustedForcemage])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain])
    .hand(P1, &[Card::Insurrection])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::TrustedForcemage),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::EliteVanguard),
Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P1, Card::Insurrection),
        Action::pass(P1),
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo { turn: 2, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Pt { player: P1, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
        Action::assert(Assertion::Pt { player: P1, card: Card::EliteVanguard, token: false, power: 2, toughness: 1 }),
    ]),
        Scenario::new("Unsummon returning the paired creature ends Trusted Forcemage's bonus")
            .interaction(&[Card::Unsummon, Card::EliteVanguard])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::EliteVanguard, Card::Forest, Card::Forest, Card::Forest, Card::Island, Card::Island, Card::Island])
    .hand(P0, &[Card::TrustedForcemage, Card::Unsummon])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::TrustedForcemage),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::EliteVanguard),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::EliteVanguard, token: false, power: 3, toughness: 2 }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P0, Card::Unsummon),
        Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
        Action::AdvanceTo { turn: 1, step: TurnStep::PostcombatMain },
        Action::assert(Assertion::Controls { player: P0, card: Card::EliteVanguard, count: 0 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
    ]),
        Scenario::new("Trusted Forcemage unpairs when Blinkmoth Nexus stops being a creature")
            .interaction(&[Card::BlinkmothNexus])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::BlinkmothNexus])
    .hand(P0, &[Card::TrustedForcemage])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::activate(P0, Card::BlinkmothNexus, 1),
        Action::pass(P0),
        Action::cast(P0, Card::TrustedForcemage),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::BlinkmothNexus),
Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::activate(P0, Card::BlinkmothNexus, 1),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo { turn: 3, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::BlinkmothNexus, token: false, power: 1, toughness: 1 }),
    ]),
        Scenario::new("Trusted Forcemage pairs with Phantasmal Bear after Lightning Bolt kills its first partner")
            .interaction(&[Card::LightningBolt, Card::PhantasmalBear, Card::EliteVanguard])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::EliteVanguard, Card::Forest, Card::Forest, Card::Forest, Card::Mountain, Card::Mountain, Card::Mountain, Card::Plains, Card::Plains, Card::Plains, Card::Island, Card::Island, Card::Island])
    .hand(P0, &[Card::PhantasmalBear, Card::TrustedForcemage, Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::TrustedForcemage),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::EliteVanguard),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::BeginningOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 3, toughness: 3 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::EliteVanguard, token: false, power: 3, toughness: 2 }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P0, Card::LightningBolt),
        Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
        Action::AdvanceTo { turn: 1, step: TurnStep::EndOfCombat },
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
        Action::pass(P0),
        Action::cast(P0, Card::PhantasmalBear),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::PhantasmalBear),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: Card::EliteVanguard, count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::PhantasmalBear, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::PhantasmalBear, token: false, power: 3, toughness: 3 }),
    ]),
        Scenario::new("Joint Assault on one paired creature pumps Trusted Forcemage too")
            .interaction(&[Card::JointAssault, Card::EliteVanguard])
            .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::EliteVanguard, Card::Forest, Card::Forest, Card::Forest, Card::Forest])
    .hand(P0, &[Card::TrustedForcemage, Card::JointAssault])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[Action::cast(P0, Card::TrustedForcemage),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::EliteVanguard),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::JointAssault),
        Action::choose(P0, DecisionKind::Target, Card::EliteVanguard),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: Card::TrustedForcemage, count: 1 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 5, toughness: 5 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::EliteVanguard, token: false, power: 5, toughness: 4 }),
    ]),
        Scenario::new("Angel's Tomb becomes a creature too late to pair with the Trusted Forcemage that woke it")
            .interaction(&[Card::AngelsTomb])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::AngelsTomb, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[Card::TrustedForcemage])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::TrustedForcemage),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo { turn: 1, step: TurnStep::End },
                Action::assert(Assertion::Pt { player: P0, card: Card::TrustedForcemage, token: false, power: 2, toughness: 2 }),
                Action::assert(Assertion::Pt { player: P0, card: Card::AngelsTomb, token: false, power: 3, toughness: 3 }),
            ]),
    ];
}
