//! A target player who is no longer legal as a spell resolves shuffles nothing, and their cards
//! stay where they are, though the cards are legal targets still (see CR 608.2b): "Illegal
//! targets, if any, won't be affected by parts of a resolving spell's effect for which they're
//! illegal." The ruling on Memory's Journey, which has the same words, says "the spell will have
//! no effect, even if the cards are still legal targets". `XMage` and Forge both move the cards,
//! so no oracle plays this scenario.

use vellum_cards::props::Prop;
use vellum_cards::{CARDS, names};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

const RITE: &str = names::RITE_OF_RENEWAL;

#[test]
fn rite_of_renewal_shuffles_nothing_for_a_player_who_gained_hexproof() {
    static SCENARIO: Scenario =
        Scenario::new("Rite of Renewal shuffles nothing for a player who gained hexproof")
            .battlefield(
                P0,
                &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
            )
            .hand(P0, &[RITE])
            .graveyard(P0, &[Prop::Vanilla])
            .battlefield(P1, &[names::PLAINS, names::PLAINS])
            .hand(P1, &[names::DAWNS_TRUCE])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(RITE),
                ME.target_count(1),
                ME.targets_player(THEM),
                ME.target_count(1),
                THEM.casts(names::DAWNS_TRUCE),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Exile, RITE, 1),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
}
