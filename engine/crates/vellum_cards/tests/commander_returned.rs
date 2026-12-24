//! A commander that its owner puts into the command zone instead of a hand was not "returned this
//! way" ([CR 903.9b]): "If a commander would be put into its owner's hand or library from
//! anywhere, its owner may put it into the command zone instead." `XMage` and Forge both count
//! the player who controlled it, so this is a native test and no oracle-checked library scenario.
//!
//! [CR 903.9b]: https://yawgatog.com/resources/magic-rules/#R9039b

use vellum_cards::{CARDS, names};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve};

const PARTY: &str = names::FAERIE_SLUMBER_PARTY;
const BEARS: &str = names::GRIZZLY_BEARS;

const POD: Scenario = Scenario::setup()
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[BEARS])
    .commander(P1, BEARS)
    .command_zone(P2, &[BEARS])
    .hand(P0, &[PARTY])
    .battlefield(P0, &[names::ISLAND; 6])
    .battlefield(P1, &[BEARS]);

/// The Bears that go to the command zone make no Faeries, and those that go to their owner's hand
/// make two.
#[test]
fn only_a_commander_put_into_a_hand_was_returned_this_way() {
    const fn party(answer: Action, zone: Zone, faeries: u8) -> [Action; 5] {
        [
            Player(P0).casts(PARTY),
            Resolve,
            answer,
            Player(P1).has(zone, BEARS, 1),
            Player(P0).controls("Faerie Token", faeries),
        ]
    }
    const KEPT: [Action; 5] = party(Player(P1).yes(), Zone::Command, 0);
    const RETURNED: [Action; 5] = party(Player(P1).no(), Zone::Hand, 2);
    vellum_scenario::run(
        &CARDS,
        &POD.titled("a commander its owner puts into the command zone")
            .actions(&KEPT),
    )
    .unwrap();
    vellum_scenario::run(
        &CARDS,
        &POD.titled("a commander its owner lets go to their hand")
            .actions(&RETURNED),
    )
    .unwrap();
}
