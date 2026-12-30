// Generated from the card store by `just card header`: notes go below the end marker.
//! Mocking Doppelganger {3}{U}
//! Creature — Shapeshifter, 0/0
//!
//! Flash
//! You may have this creature enter as a copy of a creature an opponent controls, except it has
//! "Other creatures with the same name as this creature are goaded." (They attack each combat if
//! able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NAMESAKES: Objects = permanents(Filter::All(&[
    creature(),
    Filter::SameNameAs(&Objects::This),
]));

pub static CARD: CardDef = Printed::MockingDoppelganger
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::GoadedMatching(Objects::Other(&NAMESAKES)),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOPPELGANGER: &str = Card::MockingDoppelganger;
    const BEARS: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        // P2's namesake is goaded too, and the flier has another name.
        Scenario::new("creatures with the copied name attack somebody other than you")
            .seats(3)
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P1, &[BEARS, OTHER])
            .battlefield(P2, &[BEARS])
            .hand(P0, &[DOPPELGANGER])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .library(P2, &[Card::Island; 4])
            .actions(&[
                ME.casts(DOPPELGANGER),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Attacking with none is not allowed before the namesake attacks.
                THEM.deciding(DecisionKind::Attacker, 2),
                THEM.attacks_with(BEARS),
                THEM.done_attacking(),
                THEM.attacking(BEARS, 1),
                THEM.attacking(OTHER, 0),
                Player(P2).answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(18),
            ]),
        Scenario::new("the copy goads your own namesakes but not itself")
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[DOPPELGANGER])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(DOPPELGANGER),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.attacking(BEARS, 1),
            ]),
        Scenario::new("a Doppelganger that copies nothing goads nothing and dies")
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[DOPPELGANGER])
            .actions(&[
                ME.casts(DOPPELGANGER),
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, DOPPELGANGER, 1),
            ]),
    ];
}
