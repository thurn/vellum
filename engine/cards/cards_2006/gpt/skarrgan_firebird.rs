// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrgan Firebird {4}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! Flying
//! {R}{R}{R}: Return this card from your graveyard to your hand. Activate only if an opponent was
//! dealt damage this turn.
// End of the generated card header.
// Provisional (unread 87b87d7eb21d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrganFirebird
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::bloodthirst(3),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::DealtDamage, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("skarrganfirebirdtest")
.titled("Skarrgan Firebird sacrificed by its controller can return from the graveyard after damage")
.interaction(&["Bone Splinters"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Pillarfield Ox"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Skarrgan Firebird", "Swamp", "Swamp", "Silvercoat Lion", "Mountain", "Mountain", "Mountain"])
    .hand(P1, &["Bone Splinters"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P1, "Bone Splinters"),
        Action::choose(P1, DecisionKind::Target, "Pillarfield Ox"),
        Action::choose(P1, DecisionKind::ChooseObject, "Skarrgan Firebird"),
        Action::pass(P1),
        Action::choose(P1, DecisionKind::Attacker, "Silvercoat Lion"),
        Action::pass(P1),
        Action::pass(P1),
        Action::activate(P1, "Skarrgan Firebird", 1),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: "Skarrgan Firebird", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Graveyard, card: Some("Pillarfield Ox"), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some("Bone Splinters"), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Hand, card: Some("Skarrgan Firebird"), count: 1 }),
    ]),
];
}
