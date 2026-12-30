// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Horror {4}{B}
//! Creature — Horror, 4/4
//!
//! This creature can't be blocked as long as defending player controls the most creatures or is
//! tied for the most.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that "you" control, read for each player in turn by [`Amount::Most`].
const YOUR_CREATURES: Amount = Amount::Count(&permanents_controlled_by(&Players::You, creature()));

const THEIR_CREATURES: Amount = Amount::Count(&permanents_controlled_by(
    &Players::DefendingPlayer,
    creature(),
));

pub static CARD: CardDef = Printed::HoodedHorror
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Compare(
        THEIR_CREATURES,
        Comparison::AtLeast,
        Amount::Most(Players::EachPlayer, &YOUR_CREATURES),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HORROR: &str = Card::HoodedHorror;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hooded Horror can't be blocked by a player tied for the most creatures")
            .battlefield(P0, &[HORROR])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.attacks_with(HORROR),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                THEM.controls(BEARS, 1),
            ]),
        // Its controller's own creatures are counted, Hooded Horror among them.
        Scenario::new("Hooded Horror can be blocked while its controller has more creatures")
            .battlefield(P0, &[HORROR, BEARS])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.attacks_with(HORROR),
                ME.done_attacking(),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.controls(BEARS, 0),
            ]),
        // P2 has the most creatures and P1 doesn't, so only P1 may block the one attacking them.
        Scenario::new("two Hooded Horrors each read the player they attack")
            .seats(3)
            .battlefield(P0, &[HORROR, HORROR])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[BEARS, BEARS, BEARS])
            .actions(&[
                ME.attacks_with(HORROR),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.attacks_with(HORROR),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                Player(P1).chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(20),
                Player(P1).controls(BEARS, 0),
                Player(P2).life(16),
                Player(P2).controls(BEARS, 3),
            ]),
    ];
}
