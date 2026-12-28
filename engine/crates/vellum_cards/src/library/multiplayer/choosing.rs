//! Choices among several opponents in a three-seat game, and what a commander stays.

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to, stack};

use super::{ADELINE, BOLT, POD, REKI, URZA, attacks};
use crate::library::piles::takes_face_down;
use crate::names;

/// [`POD`] with cards to draw, so that no player loses by drawing from an empty library.
const STOCKED: Scenario = POD
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8]);

const fn chooses_red() -> vellum_scenario::Action {
    Player(P0).answers(
        DecisionKind::ChooseUpTo,
        Pick::Number {
            n: Colors::RED.0.trailing_zeros() as u64,
        },
    )
}

/// Carpet of Flowers targets an opponent anew each turn and counts that player's Islands.
pub const CARPET_TARGETS: &[Scenario] = &[STOCKED
    .titled("Carpet of Flowers may target a different opponent each turn")
    .interaction(&[ADELINE, URZA, REKI])
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::CARPET_OF_FLOWERS])
    .battlefield(P1, &[names::ISLAND])
    .battlefield(P2, &[names::ISLAND, names::ISLAND])
    .actions(&[
        Player(P0).targets_player(Player(P1)),
        Resolve,
        chooses_red(),
        Player(P0).mana(ManaColor::Red, 1),
        advance_to(4, TurnStep::Draw),
        Player(P0).passes(),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        chooses_red(),
        Player(P0).mana(ManaColor::Red, 2),
    ])];

/// Curator of Destinies' controller chooses which opponent chooses a pile, once the piles are
/// separated.
pub const PILE_CHOOSER: &[Scenario] = &[STOCKED
    .titled("Curator of Destinies' controller picks the opponent who chooses a pile")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .battlefield(P0, &[names::ISLAND; 6])
    .hand(P0, &[names::CURATOR_OF_DESTINIES])
    .library(P0, &[BOLT, names::PLAINS, names::FOREST])
    .actions(&[
        Player(P0).casts(names::CURATOR_OF_DESTINIES),
        Resolve,
        Resolve,
        Player(P0).picks_up_to(BOLT),
        Player(P0).done_picking(),
        Player(P0).answers(DecisionKind::ChooseObject, Pick::Player { player: P2 }),
        takes_face_down(Player(P2)),
        Player(P0).has(Zone::Hand, BOLT, 1),
        Player(P0).has_cards(Zone::Hand, 1),
        Player(P0).has_cards(Zone::Graveyard, 2),
    ])];

/// "Fateseal 2" looks at the library of one opponent, whom the player who fateseals chooses, and it
/// "doesn't have to be the player who controlled the target creature": P1's creature goes on top of
/// P1's library, and P0 looks at P2's.
pub const FATESEALED_OPPONENT: &[Scenario] = &[STOCKED
    .titled("Spin into Myth's caster picks the opponent whose library is fatesealed")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::ISLAND; 5])
    .battlefield(P1, &[names::GRIZZLY_BEARS])
    // A land to play keeps P0 in their main phase, before P1's next draw.
    .hand(P0, &[names::SPIN_INTO_MYTH, names::PLAINS])
    .library(P2, &[names::SWAMP, names::MOUNTAIN, names::FOREST])
    .actions(&[
        Player(P0).casts(names::SPIN_INTO_MYTH),
        Resolve,
        Player(P0).answers(DecisionKind::ChooseObject, Pick::Player { player: P2 }),
        Player(P0).picks_up_to(names::SWAMP),
        Player(P0).done_picking(),
        Player(P1).library_top(&[names::GRIZZLY_BEARS, names::ISLAND]),
        Player(P2).library_top(&[names::MOUNTAIN, names::FOREST, names::SWAMP]),
    ])];

/// The token copy chooses whom it attacks, whatever its original attacks.
pub const RIDER_TOKEN_DEFENDER: &[Scenario] = &[STOCKED
    .titled("Flamerush Rider's token may attack a different opponent")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::FLAMERUSH_RIDER, names::GRIZZLY_BEARS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(names::FLAMERUSH_RIDER),
        attacks(Player(P0), Player(P1)),
        Player(P0).attacks_with(names::GRIZZLY_BEARS),
        attacks(Player(P0), Player(P1)),
        Resolve,
        attacks(Player(P0), Player(P2)),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(35),
        Player(P2).life(38),
    ])];

const HERO: &str = names::HERO_OF_BLADEHOLD;

/// Each of the two tokens chooses its own defending player.
pub const HERO_TOKEN_DEFENDERS: &[Scenario] = &[STOCKED
    .titled("Hero of Bladehold's tokens may attack different opponents")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[HERO])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(HERO),
        attacks(Player(P0), Player(P1)),
        Player(P0).answers(
            DecisionKind::TriggerOrder,
            Pick::Trigger {
                card: HERO,
                ability: 0,
            },
        ),
        Resolve,
        attacks(Player(P0), Player(P1)),
        attacks(Player(P0), Player(P2)),
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(35),
        Player(P2).life(38),
    ])];

const TOWERSHELL: &str = names::MEANDERING_TOWERSHELL;

/// The Towershell's controller chooses again as it returns, whoever it attacked before.
pub const TOWERSHELL_DEFENDER: &[Scenario] = &[STOCKED
    .titled("Meandering Towershell may return attacking a different opponent")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[TOWERSHELL])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(TOWERSHELL),
        attacks(Player(P0), Player(P1)),
        Resolve,
        advance_to(4, TurnStep::DeclareAttackers),
        Resolve,
        attacks(Player(P0), Player(P2)),
        advance_to(4, TurnStep::PostcombatMain),
        Player(P1).life(40),
        Player(P2).life(35),
    ])];

const THIEF: &str = names::NOTION_THIEF;
const JACE: &str = names::JACE_VRYNS_PRODIGY;

/// With Notion Thieves under P0 and P1, P2's draw goes to P0 and then on to P1, and neither
/// replacement applies twice.
pub const TWO_THIEVES: &[Scenario] = &[STOCKED
    .titled("two opponents' Notion Thieves pass a third player's draw along once each")
    .interaction(&[ADELINE, URZA, REKI, JACE])
    .at(3, P2, TurnStep::PrecombatMain)
    // P0's own Jace is something P0 could do once the loot has resolved, so the game stops
    // there and not at P0's next draw.
    .battlefield(P0, &[THIEF, JACE])
    .battlefield(P1, &[THIEF])
    .battlefield(P2, &[JACE])
    .hand(P2, &[names::MOUNTAIN])
    .actions(&[
        Player(P0).has_cards(Zone::Hand, 0),
        Player(P1).has_cards(Zone::Hand, 0),
        Player(P2).activates(JACE, 0),
        Resolve,
        Player(P2).chooses(DecisionKind::ChooseObject, THIEF),
        Player(P0).has_cards(Zone::Hand, 0),
        Player(P1).has(Zone::Hand, names::ISLAND, 1),
        Player(P2).has_cards(Zone::Hand, 0),
    ])];

const BRUTE: &str = names::THUNDER_BRUTE;

/// The opponent who pays tribute is chosen only as the Brute enters, after every player has
/// had the chance to respond to the spell.
pub const TRIBUTE_CHOICE: &[Scenario] = &[STOCKED
    .titled("the tribute opponent is chosen only as Thunder Brute resolves")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .hand(P0, &[BRUTE])
    .battlefield(P0, &[names::MOUNTAIN; 6])
    // P2 could respond with the Bolt, so they are asked while the spell is on the stack.
    .hand(P2, &[BOLT])
    .battlefield(P2, &[names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(BRUTE),
        stack(1),
        Player(P2).passes(),
        Player(P0).chooses_player(Player(P2)),
        Player(P2).yes(),
        Player(P0).counters(BRUTE, CounterKind::PlusOne, 3),
    ])];

/// Booby Trap's controller chooses one opponent and then a card name. Another opponent may draw
/// that card.
pub const TRAPPED_OPPONENT: &[Scenario] = &[STOCKED
    .titled("only the opponent chosen for Booby Trap is dealt damage for drawing the named card")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .hand(P0, &[names::BOOBY_TRAP])
    .battlefield(P0, &[names::PLAINS; 6])
    .library(P1, &[BOLT, names::ISLAND])
    .library(P2, &[BOLT, names::FOREST])
    .actions(&[
        Player(P0).casts(names::BOOBY_TRAP),
        Resolve,
        Player(P0).chooses_player(Player(P2)),
        Player(P0).names(BOLT),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).has(Zone::Hand, BOLT, 1),
        Player(P1).life(40),
        Player(P0).controls(names::BOOBY_TRAP, 1),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).life(30),
        Player(P1).life(40),
        Player(P0).controls(names::BOOBY_TRAP, 0),
    ])];

/// Defense Grid asks whose turn it is of the caster: neither its controller nor the player whose
/// turn it is.
pub const A_TAX_OFF_EACH_TURN: &[Scenario] = &[STOCKED
    .titled("a spell costs {3} more on the turn of any other player")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::DEFENSE_GRID])
    .hand(P1, &[names::ISLAND])
    .hand(P2, &[BOLT])
    .battlefield(P2, &[names::MOUNTAIN; 5])
    .actions(&[
        Player(P1).passes(),
        Player(P2).casts(BOLT),
        Player(P2).targets_player(Player(P0)),
        Player(P0).life(37),
        Player(P2).tapped(names::MOUNTAIN, 4),
    ])];

/// Underworld Dreams damages every opponent who draws.
pub const DREAMS_EVERY_OPPONENT: &[Scenario] = &[STOCKED
    .titled("Underworld Dreams damages each opponent who draws")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::UNDERWORLD_DREAMS])
    .actions(&[
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).life(39),
        advance_to(3, TurnStep::PrecombatMain),
        Player(P2).life(39),
        Player(P0).life(40),
    ])];

const GISELA: &str = names::GISELA_THE_BROKEN_BLADE;
const BRUNA: &str = names::BRUNA_THE_FADING_LIGHT;

/// Brisela is its controller's commander while melded, and only Gisela, the card chosen as
/// the commander, may go to the command zone as it leaves.
pub const MELDED_COMMANDER: &[Scenario] = &[STOCKED
    .titled("a melded commander leaves as two cards and only the commander may be saved")
    .interaction(&[BRUNA, URZA, REKI, names::BRISELA_VOICE_OF_NIGHTMARES])
    .at(1, P0, TurnStep::PostcombatMain)
    .command_zone(P0, &[])
    .commander(P0, GISELA)
    .permanents(P0, &[Permanent::new(GISELA), Permanent::new(BRUNA)])
    .battlefield(P1, &[names::JACE_THE_MIND_SCULPTOR])
    .actions(&[
        advance_to(1, TurnStep::End),
        Resolve,
        Player(P0).controls(names::BRISELA_VOICE_OF_NIGHTMARES, 1),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).activates(names::JACE_THE_MIND_SCULPTOR, 2),
        Resolve,
        Player(P0).yes(),
        Player(P0).has(Zone::Command, GISELA, 1),
        Player(P0).has(Zone::Command, BRUNA, 0),
        Player(P0).has(Zone::Hand, BRUNA, 1),
    ])];

const GUT: &str = names::GUT_TRUE_SOUL_ZEALOT;

/// A commander that has lost all its abilities is still its owner's commander.
pub const COMMANDER_WITHOUT_ABILITIES: &[Scenario] = &[STOCKED
    .titled("a commander that loses its abilities is still a commander")
    .interaction(&[URZA, REKI, BOLT, names::HUMILITY])
    .command_zone(P0, &[])
    .commander(P0, GUT)
    .battlefield(P0, &[GUT])
    .battlefield(P1, &[names::HUMILITY, names::MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        Player(P1).casts(BOLT),
        Player(P1).targets(GUT),
        Player(P0).yes(),
        Player(P0).has(Zone::Command, GUT, 1),
    ])];

const LURRUS: &str = names::LURRUS_OF_THE_DREAM_DEN;
const ELAS: &str = names::ELAS_IL_KOR_SADISTIC_PILGRIM;

/// Lurrus is outside its owner's 100 cards, and Elas, the commander, has mana value 2 as the
/// companion condition asks of the whole deck.
pub const COMMANDER_COMPANION: &[Scenario] = &[STOCKED
    .titled("a Commander seat may take a companion from outside its 100 cards")
    .interaction(&[ELAS, URZA, REKI])
    .command_zone(P0, &[])
    .commander(P0, ELAS)
    .battlefield(
        P0,
        &[
            ELAS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .sideboard(P0, &[LURRUS])
    .companion(P0, LURRUS)
    .actions(&[
        Player(P0).takes_companion(),
        Player(P0).has(Zone::Hand, LURRUS, 1),
        Player(P0).casts(LURRUS),
        Resolve,
        Resolve,
        Player(P0).controls(LURRUS, 1),
        Player(P0).life(41),
    ])];

const RAISED: &str = names::RAISED_BY_GIANTS;

/// Gut and a Background lead one deck by "choose a Background" ([CR 702.124k]), and both start
/// in the command zone. Each is taxed for its own casts alone ([CR 702.124d]): "When casting a
/// commander with partner, ignore how many times your other commander has been cast". The
/// casts cost 3, 6 and 5, so they tap exactly P0's fourteen lands.
///
/// [CR 702.124d]: https://yawgatog.com/resources/magic-rules/#R702124d
/// [CR 702.124k]: https://yawgatog.com/resources/magic-rules/#R702124k
pub const TWO_COMMANDERS: &[Scenario] = &[STOCKED
    .titled("both commanders of a pair are cast and each pays only its own tax")
    .interaction(&[RAISED, URZA, REKI, BOLT, names::TAIGA])
    .command_zone(P0, &[GUT, RAISED])
    .battlefield(P0, &[names::TAIGA; 14])
    .battlefield(P1, &[names::MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        Player(P0).has(Zone::Command, GUT, 1),
        Player(P0).has(Zone::Command, RAISED, 1),
        Player(P0).casts(GUT),
        Resolve,
        Player(P0).passes(),
        Player(P1).casts(BOLT),
        Player(P1).targets(GUT),
        Player(P0).yes(),
        Player(P0).casts(RAISED),
        Resolve,
        Player(P0).controls(RAISED, 1),
        Player(P0).has(Zone::Command, GUT, 1),
        Player(P0).casts(GUT),
        Resolve,
        Player(P0).pt(GUT, 10, 10),
        Player(P0).tapped(names::TAIGA, 14),
    ])];

/// Command Tower makes the colors of both commanders ([CR 702.124c]): "A rule or effect that
/// refers to your commander's color identity refers to the combined color identities of your
/// two commanders." Gut is red and Raised by Giants is green.
///
/// [CR 702.124c]: https://yawgatog.com/resources/magic-rules/#R702124c
pub const COMBINED_IDENTITY: &[Scenario] = &[
    STOCKED
        .titled("Command Tower makes the first commander's color")
        .interaction(&[GUT, RAISED, URZA, REKI])
        .command_zone(P0, &[GUT, RAISED])
        .battlefield(P0, &[names::COMMAND_TOWER, names::FOREST, names::FOREST])
        .actions(&[Player(P0).casts(GUT), Resolve, Player(P0).controls(GUT, 1)]),
    STOCKED
        .titled("Command Tower makes the second commander's color")
        .interaction(&[GUT, RAISED, URZA, REKI])
        .command_zone(P0, &[GUT, RAISED])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .permanents(P0, &[Permanent::new(names::COMMAND_TOWER)])
        .actions(&[
            Player(P0).casts(RAISED),
            Resolve,
            Player(P0).controls(RAISED, 1),
        ]),
];

const ROGRAKH: &str = names::ROGRAKH_SON_OF_ROHGAHH;
const TANA: &str = names::TANA_THE_BLOODSOWER;

/// Two commanders with partner deal P1 24 combat damage together, and neither has dealt 21
/// ([CR 702.124d]): "When determining whether a player has been dealt 21 or more combat damage
/// by the same commander, consider damage from each of your two commanders separately".
///
/// [CR 702.124d]: https://yawgatog.com/resources/magic-rules/#R702124d
pub const SEPARATE_DAMAGE: &[Scenario] = &[STOCKED
    .titled("24 combat damage from two commanders together loses no game")
    .interaction(&[TANA, URZA, REKI])
    .command_zone(P0, &[])
    .commander(P0, ROGRAKH)
    .commander(P0, TANA)
    .permanents(
        P0,
        &[
            Permanent::new(ROGRAKH).counters(CounterKind::PlusOne, 12),
            Permanent::new(TANA).counters(CounterKind::PlusOne, 10),
        ],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(ROGRAKH),
        attacks(Player(P0), Player(P1)),
        Player(P0).attacks_with(TANA),
        attacks(Player(P0), Player(P1)),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(16),
        advance_to(2, TurnStep::PrecombatMain),
        Player(P1).has_cards(Zone::Hand, 1),
    ])];

const WITNESS: &str = names::WITNESS_THE_END;

/// "Target opponent exiles two cards from their hand and loses 2 life" is about that opponent
/// alone. The other one keeps their hand and their life.
pub const ONE_WITNESS: &[Scenario] = &[STOCKED
    .titled("Witness the End leaves the opponent it doesn't target alone")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[names::SWAMP; 4])
    .hand(P0, &[WITNESS])
    .hand(P1, &[names::MOUNTAIN; 3])
    .hand(P2, &[names::FOREST, names::PLAINS, names::MOUNTAIN])
    .actions(&[
        Player(P0).casts(WITNESS),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P2).picks(names::FOREST),
        Player(P2).picks(names::MOUNTAIN),
        Player(P2).has(Zone::Exile, names::FOREST, 1),
        Player(P2).has(Zone::Exile, names::MOUNTAIN, 1),
        Player(P2).has_cards(Zone::Hand, 1),
        Player(P2).life(38),
        Player(P1).has(Zone::Hand, names::MOUNTAIN, 3),
        Player(P1).life(40),
        Player(P0).life(40),
    ])];
