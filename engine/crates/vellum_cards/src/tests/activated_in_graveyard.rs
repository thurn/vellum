//! An ability activated in a graveyard or a hand whose cost moves its card, played as scenarios
//! here instead of in the rules library. `card diverge` records an oracle that is wrong only when
//! the other oracle passes, and here both fail.
//!
//! Neerdiv, Devious Diver says: "Whenever you cast a spell from your graveyard or activate an
//! ability of a card in your graveyard, draw a card and put a +1/+1 counter on Neerdiv." Where the
//! card was as its ability was activated follows from the ability. Of scavenge, [CR 702.97a] says:
//! "Scavenge is an activated ability that functions only while the card with scavenge is in a
//! graveyard." Of cycling, [CR 702.29a] says: "Cycling is an activated ability that functions only
//! while the card with cycling is in a player’s hand." `XMage`
//! (`NeerdivDeviousDiverTriggeredAbility.checkTrigger`) and Forge
//! (`TriggerSpellAbilityCastOrCopy.performTest`) ask where the card is once the costs are paid. So
//! they miss scavenge, which has exiled its card, and count cycling, which has discarded its card.
//!
//! [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
//! [CR 702.97a]: https://yawgatog.com/resources/magic-rules/#R70297a

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::{CARDS, names, props};

const NEERDIV: &str = names::NEERDIV_DEVIOUS_DIVER;
/// "Scavenge {0}."
const SCAVENGER: &str = names::SLITHERHEAD;
/// "Cycling {2}."
const CYCLER: &str = names::DISCIPLE_OF_GRACE;
const BEARS: &str = props::GREEN_CREATURE.card;

const SCAVENGED: Scenario =
    Scenario::new("a card that its scavenge cost exiles was in a graveyard")
        .battlefield(P0, &[NEERDIV, BEARS])
        .graveyard(P0, &[SCAVENGER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(SCAVENGER, 0),
            ME.targets(BEARS),
            ME.has(Zone::Exile, SCAVENGER, 1),
            stack(2),
            Resolve,
            ME.counters(NEERDIV, CounterKind::PlusOne, 1),
        ]);

const CYCLED: Scenario = Scenario::new("a card that its cycling cost discards was in a hand")
    .battlefield(P0, &[NEERDIV, names::PLAINS, names::PLAINS])
    .hand(P0, &[CYCLER])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .actions(&[
        ME.activates(CYCLER, 0),
        ME.has(Zone::Graveyard, CYCLER, 1),
        stack(1),
        Resolve,
        ME.counters(NEERDIV, CounterKind::PlusOne, 0),
    ]);

#[test]
fn an_ability_is_of_a_card_where_it_was_activated_and_not_where_its_cost_put_it() {
    for scenario in [&SCAVENGED, &CYCLED] {
        vellum_scenario::run(&CARDS, scenario).unwrap_or_else(|e| panic!("{e}"));
    }
}
