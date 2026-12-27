//! Cards a permanent exiles as it enters, or by a triggered ability once it has, and its abilities
//! that refer to them ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a),
//! [CR 607.2b](https://yawgatog.com/resources/magic-rules/#R6072b)).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const OOZE: &str = names::MIMEOPLASM_REVERED_ONE;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const SIX_LANDS: &[&str] = &[
    names::SWAMP,
    names::FOREST,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
];

const ENTERS: &[Scenario] = &[
    Scenario::new("A permanent becomes a copy of a card it exiled as it entered")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(OOZE),
            ME.x(1),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.pt(OOZE, 3, 3),
            ME.activates(OOZE, 1),
            Resolve,
            // A 0/0 with its three counters, and the ability it copies itself with.
            ME.controls(OOZE, 0),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("X is the most cards a permanent exiles as it enters")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS, SPIRIT, BEARS])
        .actions(&[
            ME.casts(OOZE),
            ME.x(2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(SPIRIT),
            ME.pt(OOZE, 6, 6),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("A permanent may exile fewer cards than X as it enters")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS, SPIRIT])
        .actions(&[
            ME.casts(OOZE),
            ME.x(2),
            Resolve,
            ME.picks_up_to(SPIRIT),
            ME.done_picking(),
            ME.pt(OOZE, 3, 3),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const LORE: &str = names::LIVING_LORE;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const SPIKE: &str = names::LAVA_SPIKE;
const DRAW_TWO: &str = names::DIVINATION;
const FLICKER: &str = names::FLICKER_OF_FATE;
const ISLANDS: &[&str] = &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND];

/// Living Lore on the battlefield with Divination, a sorcery with mana value 3, exiled with it.
const LORE_OF_THREE: &[Permanent] = &[Permanent::new(LORE).exiled_with(&[DRAW_TWO])];

/// Living Lore attacks on turn `turn` and deals the opponent combat damage, and its ability is on
/// the stack.
const fn hits(turn: u16) -> [Action; 4] {
    [
        advance_to(turn, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(LORE),
        advance_to(turn, TurnStep::CombatDamage),
    ]
}

const HITS: [Action; 4] = hits(1);
const HITS_NEXT: [Action; 4] = hits(3);

/// "As this creature enters, exile an instant or sorcery card from your graveyard. Its power and
/// toughness are each equal to the exiled card's mana value. Whenever it deals combat damage, you
/// may sacrifice it. If you do, you may cast the exiled card without paying its mana cost." The
/// ability that lets the card be cast still finds it once the creature it was exiled with has been
/// sacrificed.
const SACRIFICED: &[Scenario] = &[
    Scenario::new("A creature exiles a card as it enters and is sacrificed to cast it")
        .interaction(&[BOLT, DRAW_TWO, SHOCK])
        .battlefield(P0, ISLANDS)
        .hand(P0, &[LORE])
        .graveyard(P0, &[BEARS, DRAW_TWO, SHOCK])
        .library(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .graveyard(P1, &[BOLT])
        .actions(&[
            ME.casts(LORE),
            Resolve,
            // Neither the creature card nor the opponent's card.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(DRAW_TWO),
            ME.has(Zone::Exile, DRAW_TWO, 1),
            ME.pt(LORE, 3, 3),
            HITS_NEXT[0],
            HITS_NEXT[1],
            HITS_NEXT[2],
            HITS_NEXT[3],
            THEM.life(17),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, LORE, 1),
            ME.chooses(DecisionKind::CastOffer, DRAW_TWO),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.has(Zone::Graveyard, DRAW_TWO, 1),
        ]),
    Scenario::new("A creature that finds no card to exile as it enters is a 0/0")
        .interaction(&[BOLT])
        .battlefield(P0, ISLANDS)
        .hand(P0, &[LORE])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BOLT])
        .actions(&[
            ME.casts(LORE),
            Resolve,
            ME.has(Zone::Graveyard, LORE, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("A creature whose exiled card leaves exile becomes a 0/0")
        .interaction(&[DRAW_TWO, names::RIFTSWEEPER])
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .permanents(P0, LORE_OF_THREE)
        .hand(P0, &[names::RIFTSWEEPER])
        .actions(&[
            ME.pt(LORE, 3, 3),
            ME.casts(names::RIFTSWEEPER),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, DRAW_TWO, 0),
            ME.has(Zone::Graveyard, LORE, 1),
        ]),
    Scenario::new("The exiled card is not cast if the creature is not sacrificed")
        .interaction(&[DRAW_TWO])
        .permanents(P0, LORE_OF_THREE)
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            Resolve,
            ME.no(),
            stack(0),
            ME.controls(LORE, 1),
            ME.has(Zone::Exile, DRAW_TWO, 1),
        ]),
    Scenario::new("An exiled card that is not cast at once stays in exile")
        .interaction(&[DRAW_TWO])
        .battlefield(P0, ISLANDS)
        .permanents(P0, LORE_OF_THREE)
        .hand(P0, &[DRAW_TWO])
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            Resolve,
            ME.yes(),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has(Zone::Graveyard, LORE, 1),
            ME.has(Zone::Exile, DRAW_TWO, 1),
            advance_to(1, TurnStep::PostcombatMain),
            // To pass or cast the other Divination, from the hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // See CR 400.7: the creature that comes back is a new object, so it can't be sacrificed for the
    // ability of the one that dealt the damage, and that one's card is not exiled with it.
    Scenario::new("A creature that left and came back is not sacrificed for its earlier ability")
        .interaction(&[DRAW_TWO, FLICKER, SHOCK])
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .permanents(P0, LORE_OF_THREE)
        .hand(P0, &[FLICKER])
        .graveyard(P0, &[SHOCK])
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            HITS[3],
            ME.casts(FLICKER),
            Resolve,
            ME.pt(LORE, 1, 1),
            Resolve,
            stack(0),
            ME.controls(LORE, 1),
            ME.has(Zone::Exile, DRAW_TWO, 1),
            ME.has(Zone::Exile, SHOCK, 1),
        ]),
    Scenario::new("A creature an opponent took in response is not sacrificed for its card")
        .interaction(&[DRAW_TWO, SHOCK, names::WORD_OF_SEIZING])
        .permanents(P0, LORE_OF_THREE)
        .battlefield(
            P1,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P1, &[names::WORD_OF_SEIZING, SHOCK])
        .actions(&[
            HITS[0],
            HITS[1],
            THEM.passes(),
            HITS[2],
            HITS[3],
            ME.passes(),
            THEM.casts(names::WORD_OF_SEIZING),
            THEM.targets(LORE),
            Resolve,
            // Nothing is asked as the ability resolves.
            stack(0),
            THEM.controls(LORE, 1),
            ME.has(Zone::Exile, DRAW_TWO, 1),
        ]),
    Scenario::new("A creature with double strike offers its card after each combat damage step")
        .interaction(&[DRAW_TWO, names::TEMUR_BATTLE_RAGE])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .permanents(P0, LORE_OF_THREE)
        .hand(P0, &[names::TEMUR_BATTLE_RAGE])
        .actions(&[
            HITS[0],
            HITS[1],
            HITS[2],
            advance_to(1, TurnStep::DeclareBlockers),
            ME.casts(names::TEMUR_BATTLE_RAGE),
            Resolve,
            advance_to(1, TurnStep::FirstStrikeDamage),
            THEM.life(17),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(14),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, DRAW_TWO),
            Resolve,
            ME.has(Zone::Graveyard, DRAW_TWO, 1),
        ]),
];

const TROVE: &str = names::HEDONISTS_TROVE;
/// Hedonist's Trove on the battlefield with two instants exiled with it.
const TROVE_OF_TWO: &[Permanent] = &[Permanent::new(TROVE).exiled_with(&[BOLT, SHOCK])];
/// A creature with a mutate cost of {1}{G}{G}.
const MUTANT: &str = names::GEMRAZER;
const MOUNTAINS: &[&str] = &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN];

/// "When this enchantment enters, exile target opponent's graveyard. You may play lands from among
/// cards exiled with this enchantment. You may cast spells from among cards exiled with this
/// enchantment. You can't cast more than one spell this way each turn." Each scenario leaves a
/// Lava Spike in hand to cast, so that the player still has a decision to make when the exiled
/// cards are not offered.
const ONE_SPELL_EACH_TURN: &[Scenario] = &[
    Scenario::new("An opponent's graveyard gives one spell and one land in a turn")
        .interaction(&[BOLT, SHOCK, SPIKE])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[TROVE, SPIKE])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[BOLT, SHOCK, names::FOREST])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(TROVE),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has_cards(Zone::Exile, 3),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            // The land card is played after the spell, and as the turn's one land.
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
            // To pass or cast the Lava Spike.
            ME.deciding(DecisionKind::Priority, 2),
            THEM.has(Zone::Exile, SHOCK, 1),
        ]),
    Scenario::new("A spell cast from exile that is countered was the one spell of the turn")
        .interaction(&[BOLT, SHOCK, SPIKE])
        .battlefield(P0, MOUNTAINS)
        .permanents(P0, TROVE_OF_TWO)
        .hand(P0, &[SPIKE])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(names::COUNTERSPELL),
            THEM.life(20),
            stack(0),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Two permanents each let one spell be cast from among the cards they exiled")
        .interaction(&[BOLT, SHOCK, SPIKE, names::MOGG_FANATIC])
        .battlefield(P0, MOUNTAINS)
        .permanents(
            P0,
            &[
                Permanent::new(TROVE).exiled_with(&[BOLT, names::MOGG_FANATIC]),
                Permanent::new(TROVE).exiled_with(&[SHOCK]),
            ],
        )
        .hand(P0, &[SPIKE])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // A card under a merged permanent keeps its ability, and its own use of it for each player.
    Scenario::new("A card under another card of its permanent still lets one spell be cast")
        .interaction(&[BOLT, MUTANT, SHOCK, SPIKE, names::OPALESCENCE])
        .battlefield(
            P0,
            &[
                names::OPALESCENCE,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .permanents(P0, TROVE_OF_TWO)
        .hand(P0, &[MUTANT, SPIKE])
        .actions(&[
            Action::Cast {
                player: P0,
                card: MUTANT,
                face: FaceIx::FRONT,
                // Its mutate cost.
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.controls(MUTANT, 1),
            stack(0),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // See CR 400.7: "An object that moves from one zone to another becomes a new object with no
    // memory of, or relation to, its previous existence."
    Scenario::new("A permanent that left and came back lets none of the earlier cards be cast")
        .interaction(&[BOLT, FLICKER, SHOCK, SPIKE])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::MOUNTAIN])
        .permanents(P0, TROVE_OF_TWO)
        .hand(P0, &[FLICKER, SPIKE])
        .actions(&[
            ME.casts(FLICKER),
            Resolve,
            Resolve,
            ME.controls(TROVE, 1),
            stack(0),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // See CR 109.5: "you" is the permanent's controller, and the player who takes it has cast
    // nothing "this way" yet.
    Scenario::new("A player who takes the permanent casts a spell its last controller could not")
        .interaction(&[BOLT, DRAW_TWO, names::CONFISCATE])
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, MOUNTAINS)
        .permanents(P0, &[Permanent::new(TROVE).exiled_with(&[BOLT, DRAW_TWO])])
        .battlefield(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P1, &[names::CONFISCATE])
        .library(
            P1,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .actions(&[
            // On an opponent's turn.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::CONFISCATE),
            THEM.targets(TROVE),
            THEM.controls(TROVE, 1),
            THEM.casts(DRAW_TWO),
            // The card drawn for the turn and two more.
            THEM.has_cards(Zone::Hand, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (OOZE, ENTERS),
    (LORE, SACRIFICED),
    (TROVE, ONE_SPELL_EACH_TURN),
];
