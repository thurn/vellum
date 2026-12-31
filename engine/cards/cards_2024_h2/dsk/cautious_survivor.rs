// Generated from the card store by `just card header`: notes go below the end marker.
//! Cautious Survivor {3}{G}
//! Creature — Elf Survivor, 4/4
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, you gain 2
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CautiousSurvivor
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&gain_life(you(), 2)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cautious Survivor's survival triggers in Relentless Assault's main phase and not again after it")
            .interaction(&[Card::RelentlessAssault])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain, Card::Mountain, Card::CautiousSurvivor])
            .hand(P0, &[Card::RelentlessAssault])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::RelentlessAssault),
                Action::choose(P0, DecisionKind::Attacker, Card::CautiousSurvivor),
                Action::AdvanceTo { turn: 1, step: TurnStep::End },
                Action::assert(Assertion::Life { player: P0, life: 22 }),
                Action::assert(Assertion::Life { player: P1, life: 16 }),
                Action::assert(Assertion::Tapped { player: P0, card: Card::CautiousSurvivor, count: 1 }),
            ]),
        Scenario::new("Ornamental Courage untapping Cautious Survivor stops its survival trigger")
            .interaction(&[Card::OrnamentalCourage])
            .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[Card::Forest, Card::CautiousSurvivor])
    .hand(P0, &[Card::OrnamentalCourage])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Attacker, Card::CautiousSurvivor),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::OrnamentalCourage),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Life { player: P0, life: 20 }),
        Action::assert(Assertion::Life { player: P1, life: 16 }),
        Action::assert(Assertion::Tapped { player: P0, card: Card::CautiousSurvivor, count: 0 }),
        Action::assert(Assertion::Pt { player: P0, card: Card::CautiousSurvivor, token: false, power: 5, toughness: 7 }),
    ]),
    ];
}
