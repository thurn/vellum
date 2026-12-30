// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucy MacLean, Positively Armed {4}{W}
//! Legendary Creature — Human Survivor, 3/5
//!
//! Golden Rule — Whenever a token enters, you may have target player other than its controller
//! create a token that's a copy of it, then you draw a card if an opponent created a token this
//! way. Do this only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const A_TOKEN_ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(Filter::Token));

/// A player other than the one who controlled the token as it entered.
const ANOTHER_PLAYER: Filter = Filter::Whose(&Players::EachOther(&Players::ThatPlayer));

pub static CARD: CardDef = Printed::LucyMacleanPositivelyArmed
    .abilities(&[Ability::triggered(&A_TOKEN_ENTERS)
        .do_only_once_each_turn()
        .target(&TargetSpec::one(TargetKind::Player, ANOTHER_PLAYER))
        .effect(&sequence(&[
            may(you(), &create_copy(target_player(), Objects::TriggeredOn)),
            if_then(
                Condition::All(&[
                    Condition::Did,
                    Condition::IsPlayer(target_player(), Players::EachOpponent),
                ]),
                &draw(you(), 1),
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Golden Rule")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LUCY: &str = Card::LucyMacleanPositivelyArmed;
    const ALARM: &str = Card::RaiseTheAlarm;
    const FOUNTAIN: &str = Card::BloodFountain;
    const BLOOD: &str = "Blood Token";
    const SOLDIER: &str = "Soldier Token";
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Lucy has an opponent copy your token, and you draw a card")
            .interaction(&[FOUNTAIN])
            .battlefield(P0, &[LUCY, Card::Swamp])
            .hand(P0, &[FOUNTAIN])
            .library(P0, &[PLAINS, PLAINS])
            .actions(&[
                ME.casts(FOUNTAIN),
                Resolve,
                Resolve,
                // The opponent is the only legal target, chosen without a question.
                Resolve,
                ME.yes(),
                THEM.controls(BLOOD, 1),
                ME.controls(BLOOD, 1),
                ME.has(Zone::Hand, PLAINS, 1),
                // The copy triggers nothing: the turn's use is gone.
                stack(0),
            ]),
        Scenario::new("Lucy copies an opponent's token for you, and you draw no card")
            .interaction(&[FOUNTAIN])
            .battlefield(P0, &[LUCY])
            .battlefield(P1, &[Card::Swamp])
            .hand(P1, &[FOUNTAIN, Card::Swamp])
            .library(P0, &[PLAINS, PLAINS])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(FOUNTAIN),
                Resolve,
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(BLOOD, 1),
                THEM.controls(BLOOD, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // Both trigger, and refusing the first leaves the second.
        Scenario::new("Lucy's use of the turn is spent when it is done, not as it triggers")
            .interaction(&[ALARM])
            .battlefield(P0, &[LUCY, PLAINS, PLAINS])
            .hand(P0, &[ALARM])
            .library(P0, &[PLAINS, PLAINS])
            .actions(&[
                ME.casts(ALARM),
                Resolve,
                stack(2),
                Resolve,
                ME.no(),
                Resolve,
                ME.yes(),
                THEM.controls(SOLDIER, 1),
                ME.has(Zone::Hand, PLAINS, 1),
                stack(0),
            ]),
        Scenario::new("Lucy can choose any player but the one whose token entered")
            .seats(4)
            .interaction(&[FOUNTAIN])
            .battlefield(P0, &[LUCY])
            .battlefield(P2, &[Card::Swamp])
            .hand(P2, &[FOUNTAIN])
            .library(P0, &[PLAINS, PLAINS])
            .at(3, P2, TurnStep::PrecombatMain)
            .actions(&[
                Player(P2).casts(FOUNTAIN),
                Resolve,
                Resolve,
                ME.deciding(DecisionKind::Target, 3),
                ME.targets_player(Player(P3)),
                Resolve,
                ME.yes(),
                Player(P3).controls(BLOOD, 1),
                Player(P1).controls(BLOOD, 0),
                ME.has(Zone::Hand, PLAINS, 1),
            ]),
    ];
}
