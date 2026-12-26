//! The opponent a gift is promised to, the choices several opponents make before anything
//! happens to any of them, and a commander returned to the command zone instead of a hand.

use vellum_card::{Castings, FaceIx, TurnStep};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use super::{ADELINE, POD, REKI, URZA};
use crate::names;
use crate::tokens::FISH_TOKEN;

const MAW: &str = names::INTO_THE_FLOOD_MAW;
const SHOOTER: &str = names::SCRAPSHOOTER;
const TALENT: &str = names::BANDITS_TALENT;
const SABERTOOTH: &str = names::TEMUR_SABERTOOTH;
const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const CRYPT: &str = names::MANA_CRYPT;

/// P0 casts `card` with its gift promised.
const fn promises(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// As [CR 702.174a] says, "As an additional cost to cast this spell, you may choose an
/// opponent." The caster promises the Fish to the opponent who is last in turn order, and
/// returns a permanent of the other.
///
/// [CR 702.174a]: https://yawgatog.com/resources/magic-rules/#R702174a
pub const GIFT_CHOICE: &[Scenario] = &[POD
    .titled("the caster of Into the Flood Maw chooses the opponent who gets the Fish")
    .interaction(&[ADELINE, URZA, REKI, CRYPT])
    .hand(P0, &[MAW])
    .battlefield(P0, &[names::ISLAND])
    .battlefield(P1, &[CRYPT])
    .actions(&[
        promises(MAW),
        Player(P0).chooses_player(Player(P2)),
        Resolve,
        Player(P1).has(Zone::Hand, CRYPT, 1),
        Player(P1).controls(FISH_TOKEN, 0),
        Player(P2).controls(FISH_TOKEN, 1),
    ])];

/// The permanent that a spell becomes gives its gift to the opponent chosen as it was cast.
pub const GIFT_PERMANENT_CHOICE: &[Scenario] = &[POD
    .titled("Scrapshooter gives its card to the opponent chosen as it was cast")
    .interaction(&[ADELINE, URZA, REKI, CRYPT])
    .hand(P0, &[SHOOTER])
    .battlefield(P0, &[names::FOREST; 3])
    .battlefield(P1, &[CRYPT])
    .library(P1, &[names::ISLAND])
    .library(P2, &[names::FOREST])
    .actions(&[
        promises(SHOOTER),
        Player(P0).chooses_player(Player(P2)),
        Resolve,
        Action::order_trigger(P0, SHOOTER, 1),
        Resolve,
        Resolve,
        Player(P1).has_cards(Zone::Hand, 0),
        Player(P2).has_cards(Zone::Hand, 1),
        Player(P1).has(Zone::Graveyard, CRYPT, 1),
    ])];

/// "Each opponent discards two cards unless they discard a nonland card" ([CR 101.4]): "If
/// multiple players would make choices and/or take actions at the same time, the active player
/// ... makes any choices required, then the next player in turn order ... Then the actions
/// happen simultaneously." P1 chooses the nonland card and P2 chooses two cards, and neither
/// has discarded while P2 still chooses.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
pub const BANDITS_TALENT_CHOICES: &[Scenario] = &[POD
    .titled("Bandit's Talent waits for every opponent's choice before anyone discards")
    .interaction(&[ADELINE, URZA, REKI])
    .hand(P0, &[TALENT])
    .battlefield(P0, &[names::SWAMP, names::SWAMP])
    .hand(P1, &[BEARS, names::ISLAND, names::ISLAND])
    .hand(P2, &[SAMBAR, names::FOREST, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(TALENT),
        Resolve,
        Resolve,
        Player(P1).yes(),
        Player(P2).deciding(DecisionKind::YesNo, 2),
        Player(P1).has(Zone::Hand, BEARS, 1),
        Player(P2).no(),
        Player(P2).picks(names::FOREST),
        Player(P2).has(Zone::Hand, names::FOREST, 1),
        Player(P1).has(Zone::Hand, BEARS, 1),
        Player(P2).picks(names::MOUNTAIN),
        Player(P1).has(Zone::Graveyard, BEARS, 1),
        Player(P1).has_cards(Zone::Graveyard, 1),
        Player(P2).has(Zone::Hand, SAMBAR, 1),
        Player(P2).has_cards(Zone::Graveyard, 2),
    ])];

/// "You may return another creature you control to its owner's hand. If you do, ..." asks
/// whether the player did it, "regardless of what events actually occurred" ([CR 118.12]): the
/// commander goes to the command zone instead of the hand, and Temur Sabertooth survives
/// Lightning Bolt and the damage it already has.
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
pub const SABERTOOTH_COMMANDER: &[Scenario] = &[POD
    .titled("Temur Sabertooth is indestructible though its commander went to the command zone")
    .interaction(&[ADELINE, URZA, REKI, super::BOLT])
    .battlefield(
        P0,
        &[
            SABERTOOTH,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::FOREST,
            names::FOREST,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[super::BOLT])
    .actions(&[
        Player(P0).casts(ADELINE),
        Resolve,
        Player(P0).controls(ADELINE, 1),
        Player(P0).activates(SABERTOOTH, 0),
        Resolve,
        // To return a creature, and then to put the commander into the command zone.
        Player(P0).yes(),
        Player(P0).yes(),
        Player(P0).has(Zone::Command, ADELINE, 1),
        Player(P0).casts(super::BOLT),
        Player(P0).targets(SABERTOOTH),
        Resolve,
        Player(P0).controls(SABERTOOTH, 1),
    ])];

/// "Any opponent may sacrifice a creature of their choice. If no one does, transform this
/// creature." Every opponent is asked, and one who sacrifices is enough to stop it, whatever the
/// opponents after them choose.
pub const ANY_OPPONENT_SACRIFICES: &[Scenario] = &[
    TRAVELER_UPKEEP
        .titled("one of two opponents sacrifices a creature, and Innocent Traveler stays")
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Player(P1).yes(),
            Player(P2).no(),
            Player(P1).has(Zone::Graveyard, BEARS, 1),
            Player(P2).controls(SAMBAR, 1),
            Player(P0).controls(names::INNOCENT_TRAVELER, 1),
        ]),
    TRAVELER_UPKEEP
        .titled("neither of two opponents sacrifices, and Innocent Traveler transforms")
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            Resolve,
            Player(P1).no(),
            Player(P2).no(),
            Player(P0).controls("Malicious Invader", 1),
        ]),
];

/// P0's Innocent Traveler, which triggers in P0's next upkeep, and a creature of each opponent.
const TRAVELER_UPKEEP: Scenario = POD
    .at(3, P2, TurnStep::End)
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::INNOCENT_TRAVELER])
    .battlefield(P1, &[BEARS])
    .battlefield(P2, &[SAMBAR])
    .library(P0, &[names::SWAMP])
    .library(P1, &[names::SWAMP])
    .library(P2, &[names::SWAMP]);
