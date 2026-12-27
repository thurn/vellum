//! What a turn and a spell remember of casting: how many spells each player cast from their own
//! hand, how many of a kind they cast, what held as a spell was cast, and how many modes were
//! chosen for it ([CR 601.2i]): "Once the steps described in 601.2a–h are completed, effects that
//! modify the characteristics of the spell as it's cast are applied, then the spell becomes
//! cast."
//!
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i

mod dragon_bonus;
mod namesake;

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const JEM: &str = names::JEM_LIGHTFOOTE_SKY_EXPLORER;
const LIZARD: &str = names::MAGEBANE_LIZARD;
const STEER: &str = names::STEER_CLEAR;
const RIKU: &str = names::RIKU_OF_MANY_PATHS;
const BOLT: &str = names::LIGHTNING_BOLT;
const DODGE: &str = names::ARTFUL_DODGE;
const FORK: &str = names::FORK;
const CONFLUENCE: &str = names::FIERY_CONFLUENCE;
const SLAGSTORM: &str = names::SLAGSTORM;
const STEPS: &str = names::THREE_STEPS_AHEAD;
/// A Mount, 2/2.
const MOUNT: &str = names::CAUSTIC_BRONCO;
/// A 2/4 creature, which survives 2 damage and not 4.
const TOUGH: &str = names::INVENTIVE_WINGSMITH;
const ROAR: &str = names::DRACONIC_ROAR;
const SCORN: &str = names::SILUMGARS_SCORN;
const RAGE: &str = names::URZAS_RAGE;
const DRAGON: &str = names::SHIVAN_DRAGON;
/// A 1/1 Dragon, because it is every creature type.
const CHANGELING: &str = names::MOTHDUST_CHANGELING;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const COUNTERSPELL: &str = props::INSTANT.card;
/// The 1/1 token of the third mode.
const BIRD: &str = "Bird Token";

/// `who` chooses the mode printed at `index`, counted from 0.
const fn mode(who: Player, index: u8) -> Action {
    who.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// Player 0 casts `card` and pays its optional additional cost.
const fn reveals_for(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// "If you haven't cast a spell from your hand this turn", asked as the end step begins and as
/// the ability resolves ([CR 603.4]): "it checks the stated condition again as it resolves".
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
const FROM_HAND: &[Scenario] = &[
    Scenario::new("Jem Lightfoote draws at the end of a turn with no spell cast from hand")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A spell from hand that was countered still counts for Jem Lightfoote")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BEARS),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("A spell cast with flashback does not count for Jem Lightfoote")
        .interaction(&[DODGE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::ISLAND])
        .graveyard(P0, &[DODGE])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: DODGE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A spell cast from hand in response stops Jem Lightfoote's draw")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::End),
            stack(1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("The opponent's spell does not count for Jem Lightfoote")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[JEM])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "The number of noncreature spells they've cast this turn", which is settled as the ability
/// resolves ([CR 608.2h]): "the answer is determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const OF_A_KIND: &[Scenario] = &[
    Scenario::new("Magebane Lizard counts each noncreature spell and no creature spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[LIZARD, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, THOPTER, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(19),
            Resolve,
            ME.casts(THOPTER),
            stack(1),
            Resolve,
            ME.life(19),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(17),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("Magebane Lizard counts a spell cast before it entered and a countered one")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, LIZARD, BOLT])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            THEM.life(20),
            ME.casts(LIZARD),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Magebane Lizard counts each player's spells apart")
        .interaction(&[BOLT])
        .battlefield(P0, &[LIZARD, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(19),
            Resolve,
            THEM.life(17),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            // The opponent's first noncreature spell, though the turn's second.
            THEM.life(16),
        ]),
];

/// Attack with the 2/4 creature in the first turn, for Steer Clear to have a target.
const ATTACKS: [Action; 3] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(TOUGH),
];

/// "If you controlled a Mount as you cast this spell": the answer is settled as the spell
/// becomes cast, and a copy, which was not cast, has none ([CR 707.10]): "a copy of a spell
/// isn't cast".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const AS_CAST: &[Scenario] = &[
    Scenario::new("Steer Clear deals 4 damage though the Mount is gone as it resolves")
        .interaction(&[MOUNT, TOUGH, BOLT])
        .battlefield(P0, &[MOUNT, TOUGH, names::PLAINS, names::MOUNTAIN])
        .hand(P0, &[STEER, BOLT])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.done_attacking(),
            ME.casts(STEER),
            ME.casts(BOLT),
            ME.targets(MOUNT),
            Resolve,
            ME.controls(MOUNT, 0),
            ME.controls(TOUGH, 1),
            Resolve,
            ME.controls(TOUGH, 0),
        ]),
    Scenario::new("Steer Clear deals 2 damage when only the opponent controls a Mount")
        .interaction(&[MOUNT, TOUGH])
        .battlefield(P0, &[TOUGH, names::PLAINS])
        .hand(P0, &[STEER])
        .battlefield(P1, &[MOUNT])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.casts(STEER),
            Resolve,
            ME.controls(TOUGH, 1),
        ]),
    Scenario::new("A copy of Steer Clear deals 2 damage where the spell itself deals 4")
        .interaction(&[MOUNT, TOUGH, FORK])
        .battlefield(
            P0,
            &[
                MOUNT,
                TOUGH,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[STEER, FORK])
        .actions(&[
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ME.done_attacking(),
            ME.casts(STEER),
            ME.casts(FORK),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(TOUGH, 1),
            Resolve,
            ME.controls(TOUGH, 0),
        ]),
];

/// Player 0 can cast Draconic Roar at the one creature of player 1, a 2/2.
const ROARS: Scenario = Scenario::setup()
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[BEARS]);

/// "If you revealed a Dragon card or controlled a Dragon as you cast this spell, Draconic Roar
/// deals 3 damage to that creature's controller": who that is, is settled as the spell resolves
/// ([CR 608.2h]), and nothing is dealt where the creature is no legal target any more
/// ([CR 608.2b]): "If all its targets, for every instance of the word 'target,' are now illegal,
/// the spell or ability doesn't resolve."
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const ROARED: &[Scenario] = &[
    ROARS
        .titled("Draconic Roar damages the creature's controller for a Dragon card revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[ROAR, DRAGON])
        .actions(&[
            reveals_for(ROAR),
            ME.has(Zone::Hand, DRAGON, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(17),
            ME.life(20),
            ME.has(Zone::Hand, DRAGON, 1),
        ]),
    ROARS
        .titled("Draconic Roar damages only the creature where the Dragon card is not revealed")
        .interaction(&[DRAGON])
        .hand(P0, &[ROAR, DRAGON])
        .actions(&[
            ME.casts(ROAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    ROARS
        .titled("Draconic Roar damages the creature's controller once for two reasons")
        .interaction(&[DRAGON])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, DRAGON])
        .hand(P0, &[ROAR, DRAGON])
        .actions(&[
            reveals_for(ROAR),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(17),
        ]),
    ROARS
        .titled("Draconic Roar damages no player for a Dragon that only the opponent controls")
        .interaction(&[DRAGON])
        .battlefield(P1, &[DRAGON])
        .hand(P0, &[ROAR])
        .actions(&[
            ME.casts(ROAR),
            Resolve,
            THEM.controls(DRAGON, 1),
            THEM.life(20),
        ]),
    ROARS
        .titled(
            "Draconic Roar damages the creature's controller though the Dragon died in response",
        )
        .interaction(&[CHANGELING, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, CHANGELING])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P0, &[ROAR])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(ROAR),
            ME.targets(BEARS),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 0),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(17),
        ]),
    ROARS
        .titled("Draconic Roar damages no player for a Dragon sacrificed for its mana")
        .interaction(&[DRAGON, names::ASHNODS_ALTAR])
        .battlefield(P0, &[MOUNTAIN, names::ASHNODS_ALTAR, DRAGON])
        .hand(P0, &[ROAR])
        .actions(&[
            ME.casts(ROAR),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    ROARS
        .titled("Draconic Roar damages the player who took the creature in response")
        .interaction(&[DRAGON, names::WORD_OF_SEIZING])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[ROAR, DRAGON, names::WORD_OF_SEIZING])
        .actions(&[
            reveals_for(ROAR),
            ME.casts(names::WORD_OF_SEIZING),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(17),
            THEM.life(20),
        ]),
    ROARS
        .titled("Draconic Roar damages no player once its target has died")
        .interaction(&[DRAGON, BOLT])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P0, &[ROAR, DRAGON])
        .hand(P1, &[BOLT])
        .actions(&[
            reveals_for(ROAR),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, ROAR, 1),
            THEM.life(20),
        ]),
    ROARS
        .titled("Draconic Roar damages the one opponent who controls the creature")
        .seats(3)
        .interaction(&[DRAGON, TOUGH])
        .battlefield(P1, &[TOUGH])
        .battlefield(P2, &[BEARS])
        .hand(P0, &[ROAR, DRAGON])
        .actions(&[
            reveals_for(ROAR),
            ME.targets(BEARS),
            Resolve,
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            Player(P2).life(17),
            THEM.life(20),
            ME.life(20),
        ]),
];

/// A copy has the reveal that was paid for the spell, and was not itself cast ([CR 707.10]).
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const COPIED_ROAR: &[Scenario] = &[
    ROARS
        .titled("A copy of Draconic Roar damages the controller for the Dragon card revealed")
        .interaction(&[DRAGON, TOUGH, FORK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[TOUGH])
        .hand(P0, &[ROAR, DRAGON, FORK])
        .actions(&[
            reveals_for(ROAR),
            ME.casts(FORK),
            Resolve,
            stack(2),
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.life(14),
            THEM.has(Zone::Graveyard, TOUGH, 1),
        ]),
    ROARS
        .titled("A copy of Draconic Roar damages no player for a Dragon controlled")
        .interaction(&[DRAGON, TOUGH, FORK])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, DRAGON])
        .battlefield(P1, &[TOUGH])
        .hand(P0, &[ROAR, FORK])
        .actions(&[
            ME.casts(ROAR),
            ME.targets(TOUGH),
            ME.casts(FORK),
            Resolve,
            ME.targets(TOUGH),
            stack(2),
            Resolve,
            THEM.life(20),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Graveyard, TOUGH, 1),
        ]),
];

/// Player 1 can cast Lightning Bolt at player 0 with one mana left, and player 0 can answer it
/// with Silumgar's Scorn.
const SCORNS: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(P0, &[ISLAND, ISLAND])
    .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
    .hand(P1, &[BOLT]);

/// "Counter target spell unless its controller pays {1}. If you revealed a Dragon card or
/// controlled a Dragon as you cast this spell, counter that spell instead": no one is asked to pay
/// where the condition held.
const SCORNED: &[Scenario] = &[
    SCORNS
        .titled("Silumgar's Scorn asks for no payment after a Dragon card was revealed")
        .interaction(&[BOLT, DRAGON])
        .hand(P0, &[SCORN, DRAGON])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            reveals_for(SCORN),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, BOLT, 1),
            THEM.tapped(MOUNTAIN, 1),
            ME.has(Zone::Hand, DRAGON, 1),
            ME.life(20),
        ]),
    SCORNS
        .titled("Silumgar's Scorn lets its target resolve for {1} where no Dragon was revealed")
        .interaction(&[BOLT, DRAGON])
        .hand(P0, &[SCORN, DRAGON])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(SCORN),
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            THEM.tapped(MOUNTAIN, 2),
            Resolve,
            ME.life(17),
        ]),
    SCORNS
        .titled("Silumgar's Scorn counters a spell whose controller does not pay {1}")
        .hand(P0, &[SCORN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(SCORN),
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::No),
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.life(20),
        ]),
    SCORNS
        .titled("Silumgar's Scorn asks for no payment though the Dragon died in response")
        .interaction(&[BOLT, CHANGELING])
        .battlefield(P0, &[ISLAND, ISLAND, CHANGELING])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SCORN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.casts(SCORN),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANGELING),
            Resolve,
            ME.controls(CHANGELING, 0),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, BOLT, 2),
            THEM.tapped(MOUNTAIN, 2),
            ME.life(20),
        ]),
    SCORNS
        .titled(
            "Silumgar's Scorn with a Dragon card revealed leaves a spell that can't be countered",
        )
        .interaction(&[RAGE, DRAGON])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SCORN, DRAGON])
        .hand(P1, &[RAGE])
        .actions(&[
            THEM.casts(RAGE),
            THEM.targets_player(ME),
            reveals_for(SCORN),
            Resolve,
            stack(1),
            Resolve,
            ME.life(17),
        ]),
    SCORNS
        .titled("Silumgar's Scorn asks the one opponent who controls the spell to pay")
        .seats(3)
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[])
        .battlefield(P2, &[MOUNTAIN, MOUNTAIN])
        .hand(P2, &[BOLT])
        .hand(P0, &[SCORN])
        .actions(&[
            Player(P2).casts(BOLT),
            Player(P2).targets_player(ME),
            ME.casts(SCORN),
            Resolve,
            Player(P2).answers(DecisionKind::YesNo, Pick::Yes),
            Player(P2).tapped(MOUNTAIN, 2),
            THEM.tapped(MOUNTAIN, 0),
            Resolve,
            ME.life(17),
        ]),
];

/// A copy has the reveal that was paid for the spell, and was not itself cast ([CR 707.10]).
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
const COPIED_SCORN: &[Scenario] = &[
    SCORNS
        .titled("A copy of Silumgar's Scorn asks for no payment for the Dragon card revealed")
        .interaction(&[BOLT, DRAGON, FORK])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SCORN, DRAGON, FORK])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            reveals_for(SCORN),
            ME.casts(FORK),
            ME.targets(SCORN),
            Resolve,
            ME.targets(BOLT),
            stack(3),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            THEM.tapped(MOUNTAIN, 1),
            stack(1),
            Resolve,
            ME.life(20),
        ]),
    SCORNS
        .titled("A copy of Silumgar's Scorn asks for {1} though a Dragon was controlled")
        .interaction(&[BOLT, DRAGON, FORK])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, DRAGON])
        .hand(P0, &[SCORN, FORK])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(SCORN),
            ME.casts(FORK),
            ME.targets(SCORN),
            Resolve,
            ME.targets(BOLT),
            stack(3),
            Resolve,
            THEM.answers(DecisionKind::YesNo, Pick::Yes),
            THEM.tapped(MOUNTAIN, 2),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.life(20),
        ]),
];

/// "Whenever you cast a modal spell, choose up to X, where X is the number of times you chose a
/// mode for that spell" ([CR 700.2d]): "If a particular mode is chosen multiple times, the spell
/// is treated as if that mode appeared that many times in sequence."
///
/// [CR 700.2d]: https://yawgatog.com/resources/magic-rules/#R7002d
const MODES_CHOSEN: &[Scenario] = &[
    Scenario::new("One mode chosen for a spell gives Riku's controller one mode")
        .interaction(&[SLAGSTORM])
        .battlefield(
            P0,
            &[RIKU, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[SLAGSTORM])
        .actions(&[
            ME.casts(SLAGSTORM),
            mode(ME, 1),
            mode(ME, 1),
            stack(2),
            Resolve,
            ME.counters(RIKU, CounterKind::PlusOne, 1),
            ME.pt(RIKU, 4, 4),
            Resolve,
            ME.life(17),
            THEM.life(17),
        ]),
    Scenario::new("A mode chosen three times gives Riku's controller three modes")
        .interaction(&[CONFLUENCE])
        .battlefield(
            P0,
            &[
                RIKU,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[CONFLUENCE])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(CONFLUENCE),
            mode(ME, 1),
            mode(ME, 1),
            mode(ME, 1),
            mode(ME, 0),
            mode(ME, 1),
            mode(ME, 2),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.counters(RIKU, CounterKind::PlusOne, 1),
            ME.controls(BIRD, 1),
            Resolve,
            THEM.life(14),
            // "Until the end of your next turn, you may play it."
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new("Riku's controller may choose fewer modes than a spree spell had")
        .interaction(&[STEPS])
        .battlefield(
            P0,
            &[
                RIKU,
                props::VANILLA.card,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[STEPS])
        .library(P0, &[names::FOREST, names::FOREST, names::FOREST])
        .actions(&[
            ME.casts(STEPS),
            mode(ME, 1),
            mode(ME, 2),
            ME.targets(props::VANILLA.card),
            mode(ME, 2),
            ME.answers(DecisionKind::Mode, Pick::Pass),
            stack(2),
            Resolve,
            ME.counters(RIKU, CounterKind::PlusOne, 0),
            ME.has_cards(Zone::Exile, 0),
            ME.controls(BIRD, 1),
            Resolve,
            ME.controls(props::VANILLA.card, 2),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Riku does not trigger on a spell with no modes")
        .interaction(&[BOLT])
        .battlefield(P0, &[RIKU, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.counters(RIKU, CounterKind::PlusOne, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JEM, FROM_HAND),
    (LIZARD, OF_A_KIND),
    (STEER, AS_CAST),
    (ROAR, ROARED),
    (ROAR, COPIED_ROAR),
    (SCORN, SCORNED),
    (SCORN, COPIED_SCORN),
    (
        names::DRAGONLORDS_PREROGATIVE,
        dragon_bonus::PREROGATIVE_SCENARIOS,
    ),
    (names::ORATOR_OF_OJUTAI, dragon_bonus::ORATOR_SCENARIOS),
    (
        names::SCALEGUARD_SENTINELS,
        dragon_bonus::SENTINELS_SCENARIOS,
    ),
    (RIKU, MODES_CHOSEN),
    (names::DRAGONLORD_KOLAGHAN, namesake::SCENARIOS),
];
