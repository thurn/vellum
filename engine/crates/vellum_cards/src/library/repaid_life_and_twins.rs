//! Copies of spells and abilities whose cost says which are copied: an activation that took life,
//! copied for that much life again, the next spell or ability with {X} in its cost
//! ([CR 107.3]), and the next instant or sorcery after combat damage. Beside them, a token
//! that gets a copy of each Aura and Equipment on its maker, and a creature that
//! becomes a copy of what its own cost sacrificed ([CR 707.2]).
//!
//! [CR 107.3]: https://yawgatog.com/resources/magic-rules/#R1073
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::{Colors, CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const VERRAK: &str = names::VERRAK_WARPED_SENGIR;
const MAGUS: &str = names::MAGUS_LUCEA_KANE;
const SHAMAN: &str = names::TZAANGOR_SHAMAN;
const STANGG: &str = names::STANGG_ECHO_WARRIOR;
const DANE: &str = names::THE_EVER_CHANGING_DANE;
const DYNAMO: &str = names::THE_PEREGRINE_DYNAMO;
const TWIN: &str = "Stangg Twin";

/// "{B}, Pay 2 life: Draw a card."
const GREED: &str = names::GREED;
/// "{R/P}: This creature gets +1/+0 until end of turn."
const SOULEATER: &str = names::IMMOLATING_SOULEATER;
/// "{X}{B}, {T}, Pay X life: This creature endures X."
const KRUMAR: &str = names::KRUMAR_INITIATE;
/// "For each {B} in a cost, you may pay 2 life rather than pay that mana."
const KRRIK: &str = names::KRRIK_SON_OF_YAWGMOTH;
/// "{T}: This creature deals 1 damage to any target."
const TIM: &str = names::PRODIGAL_SORCERER;
/// "{X}: Put X tower counters on this enchantment."
const PINNACLE: &str = names::HELIX_PINNACLE;
/// {X}{R}: X damage to any target.
const BLAZE: &str = names::BLAZE;
/// {X}{X}, enters with X +1/+1 counters.
const BALLISTA: &str = names::WALKING_BALLISTA;
/// {R}: 2 damage to any target.
const SHOCK: &str = names::SHOCK;
const STIFLE: &str = names::STIFLE;
/// {1}{R} sorcery: target creature gains double strike.
const STROBE: &str = names::ASSAULT_STROBE;
/// +2/+0, equip {1}.
const SPLITTER: &str = names::BONESPLITTER;
/// {W}: +1/+2.
const HOLY: &str = names::HOLY_STRENGTH;
/// {1}{B}{B}: destroy target creature.
const KILL: &str = names::MURDER;
/// Legendary, "{T}: Draw three cards." and "{2}{U}{U}: Return Arcanis to its owner's hand."
const ARCANIS: &str = names::ARCANIS_THE_OMNIPOTENT;
/// A 5/5 for {4}{R}{R}.
const DRAGON: &str = names::SHIVAN_DRAGON;
/// Twice as many tokens are created.
const LIVES: &str = names::PARALLEL_LIVES;
const BEARS: &str = props::GREEN_CREATURE.card;

const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

/// Pays `n` of the cost's symbols with life.
const fn with_life(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

const REPAID: &[Scenario] = &[
    Scenario::new("Verrak copies an ability for the life its activation cost")
        .interaction(&[GREED])
        .battlefield(P0, &[VERRAK, GREED, SWAMP])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(GREED, 0),
            ME.life(18),
            stack(2),
            Resolve,
            ME.yes(),
            ME.life(16),
            // The copy resolves before the original.
            stack(2),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Verrak's controller may decline to pay the life again")
        .interaction(&[GREED])
        .battlefield(P0, &[VERRAK, GREED, SWAMP])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(GREED, 0),
            Resolve,
            ME.no(),
            ME.life(18),
            // Only the original is left to resolve.
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            stack(0),
        ]),
    Scenario::new("Verrak's controller can't copy an ability with too little life left")
        .interaction(&[GREED])
        .life(P0, 3)
        .battlefield(P0, &[VERRAK, GREED, SWAMP])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(GREED, 0),
            ME.life(1),
            stack(2),
            Resolve,
            ME.life(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            stack(0),
        ]),
    Scenario::new("Verrak counts the 2 life paid for a Phyrexian mana symbol")
        .interaction(&[SOULEATER])
        .battlefield(P0, &[VERRAK, SOULEATER])
        .actions(&[
            ME.activates(SOULEATER, 0),
            ME.life(18),
            stack(2),
            Resolve,
            ME.yes(),
            ME.life(16),
            Resolve,
            Resolve,
            ME.pt(SOULEATER, 3, 1),
        ]),
    Scenario::new("Verrak ignores a Phyrexian mana symbol paid with mana")
        .interaction(&[SOULEATER])
        .battlefield(P0, &[VERRAK, SOULEATER, MOUNTAIN])
        .actions(&[
            ME.activates(SOULEATER, 0),
            with_life(0),
            ME.life(20),
            Resolve,
            ME.pt(SOULEATER, 2, 1),
            stack(0),
        ]),
    Scenario::new("Verrak repays each activation of one source for what it took")
        .interaction(&[SOULEATER])
        .battlefield(P0, &[VERRAK, SOULEATER, MOUNTAIN])
        .actions(&[
            ME.activates(SOULEATER, 0),
            with_life(1),
            stack(2),
            // In response, with mana.
            ME.activates(SOULEATER, 0),
            with_life(0),
            stack(3),
            Resolve,
            ME.life(18),
            stack(2),
            Resolve,
            ME.yes(),
            ME.life(16),
        ]),
    Scenario::new("Verrak repays X life")
        .interaction(&[KRUMAR])
        .battlefield(P0, &[VERRAK, KRUMAR, SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(KRUMAR, 0),
            ME.x(2),
            ME.life(18),
            stack(2),
            Resolve,
            ME.yes(),
            ME.life(16),
        ]),
    Scenario::new("Verrak counts life paid in place of black mana")
        .interaction(&[GREED, KRRIK])
        .battlefield(P0, &[VERRAK, GREED, KRRIK])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(GREED, 0),
            // 2 for the {B}, and the 2 the cost says.
            ME.life(16),
            stack(2),
            Resolve,
            ME.yes(),
            ME.life(12),
        ]),
    Scenario::new("Verrak does not trigger on an ability that cost no life")
        .interaction(&[TIM])
        .battlefield(P0, &[VERRAK, TIM])
        .actions(&[
            ME.activates(TIM, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            stack(0),
        ]),
    Scenario::new("Verrak does not trigger on another player's activation")
        .interaction(&[GREED])
        .battlefield(P0, &[VERRAK])
        .battlefield(P1, &[GREED, SWAMP])
        .library(P1, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            THEM.activates(GREED, 0),
            THEM.life(18),
            ME.life(20),
            THEM.has_cards(Zone::Hand, 1),
            stack(0),
        ]),
    Scenario::new("Verrak copies an ability that was countered while his own waited")
        .interaction(&[GREED, STIFLE])
        .battlefield(P0, &[VERRAK, GREED, SWAMP])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(GREED, 0),
            stack(2),
            THEM.casts(STIFLE),
            THEM.targets(GREED),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(16),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const WITH_X: &[Scenario] = &[
    Scenario::new("Magus Lucea Kane copies the next spell with {X}, past one without")
        .interaction(&[SHOCK, BLAZE])
        .hand(P0, &[SHOCK, BLAZE])
        .battlefield(P0, &[MAGUS, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(MAGUS, 1),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.casts(BLAZE),
            ME.x(2),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(16),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("Magus Lucea Kane copies one ability with {X}, and not the one after it")
        .interaction(&[PINNACLE])
        .battlefield(P0, &[MAGUS, PINNACLE, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(MAGUS, 1),
            ME.activates(PINNACLE, 0),
            ME.x(3),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.counters(PINNACLE, CounterKind::Tower, 3),
            Resolve,
            // The rest of the mana.
            ME.activates(PINNACLE, 0),
            ME.x(2),
            Resolve,
            ME.counters(PINNACLE, CounterKind::Tower, 8),
            stack(0),
        ]),
    Scenario::new("Magus Lucea Kane copies a mana ability with {X}")
        .interaction(&[names::WIZARDS_ROCKETS])
        .battlefield(P0, &[MAGUS, names::WIZARDS_ROCKETS])
        .library(P0, &[PLAINS; 4])
        .actions(&[
            ME.activates(MAGUS, 1),
            ME.activates(names::WIZARDS_ROCKETS, 1),
            ME.x(1),
            ME.chooses_color(Colors::RED),
            ME.chooses(DecisionKind::TriggerOrder, names::WIZARDS_ROCKETS),
            stack(2),
            Resolve,
            Resolve,
            ME.chooses_color(Colors::BLUE),
            ME.mana(ManaColor::Blue, 1),
            ME.mana(ManaColor::Red, 1),
        ]),
    Scenario::new("Magus Lucea Kane copies a permanent spell, which becomes a token")
        .interaction(&[BALLISTA])
        .hand(P0, &[BALLISTA])
        .battlefield(P0, &[MAGUS])
        .actions(&[
            ME.activates(MAGUS, 1),
            ME.casts(BALLISTA),
            ME.x(1),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(BALLISTA, 1),
            ME.counters(BALLISTA, CounterKind::PlusOne, 1),
            Resolve,
            ME.controls(BALLISTA, 2),
        ]),
    Scenario::new("Magus Lucea Kane's copy waits only until the turn ends")
        .interaction(&[PINNACLE])
        .battlefield(P0, &[MAGUS, PINNACLE, PLAINS])
        .actions(&[
            ME.activates(MAGUS, 1),
            ME.passes(),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.activates(PINNACLE, 0),
            ME.x(1),
            Resolve,
            // No copy was put on the stack.
            ME.counters(PINNACLE, CounterKind::Tower, 1),
            stack(0),
        ]),
];

const NEXT_SPELL: &[Scenario] = &[
    Scenario::new("Tzaangor Shaman copies the next instant or sorcery after its combat damage")
        .interaction(&[SHOCK])
        .hand(P0, &[SHOCK, SHOCK])
        .battlefield(P0, &[SHAMAN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHAMAN),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(13),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            advance_to(1, TurnStep::End),
            THEM.life(11),
        ]),
    Scenario::new("Tzaangor Shaman with double strike copies the next spell twice")
        .interaction(&[SHOCK, STROBE])
        .hand(P0, &[SHOCK, STROBE])
        .battlefield(P0, &[SHAMAN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(STROBE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHAMAN),
            advance_to(1, TurnStep::FirstStrikeDamage),
            Resolve,
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(8),
        ]),
];

const TWINS: &[Scenario] = &[
    Scenario::new("Stangg's twin gets a copy of each Aura and Equipment until the end step")
        .interaction(&[SPLITTER, HOLY])
        .hand(P0, &[HOLY])
        .battlefield(P0, &[STANGG, SPLITTER, PLAINS, PLAINS])
        .actions(&[
            ME.casts(HOLY),
            Resolve,
            ME.activates(SPLITTER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STANGG),
            Resolve,
            ME.attacking(TWIN, 1),
            ME.token_pt(TWIN, 6, 6),
            ME.controls(SPLITTER, 2),
            ME.controls(HOLY, 2),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(8),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(TWIN, 0),
            ME.controls(SPLITTER, 1),
            ME.controls(HOLY, 1),
            ME.pt(STANGG, 6, 6),
        ]),
    Scenario::new("Stangg's twin comes alone when nothing is attached to Stangg")
        .interaction(&[SPLITTER])
        .battlefield(P0, &[STANGG, SPLITTER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STANGG),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.token_pt(TWIN, 3, 4),
            ME.controls(SPLITTER, 1),
        ]),
    Scenario::new("Stangg's twin gets a copy of the Equipment Stangg had as he died")
        .interaction(&[SPLITTER, KILL])
        .battlefield(P0, &[STANGG, SPLITTER, PLAINS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[KILL])
        .actions(&[
            ME.activates(SPLITTER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STANGG),
            ME.casts(KILL),
            Resolve,
            ME.controls(STANGG, 0),
            Resolve,
            ME.controls(SPLITTER, 2),
            ME.token_pt(TWIN, 5, 4),
        ]),
];

const DOUBLED: &[Scenario] = &[Scenario::new(
    "a doubled twin still gets two copies of each Equipment, and all are sacrificed",
)
.interaction(&[SPLITTER, LIVES])
.battlefield(P0, &[STANGG, SPLITTER, LIVES, PLAINS])
.actions(&[
    ME.activates(SPLITTER, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(STANGG),
    // The twins are legendary: one is left, and the copies stay on the battlefield.
    ME.chooses(DecisionKind::ChooseObject, TWIN),
    advance_to(1, TurnStep::DeclareBlockers),
    ME.controls(SPLITTER, 3),
])];

const SHAPES: &[Scenario] = &[
    Scenario::new("The Ever-Changing 'Dane copies what it sacrificed and keeps its ability")
        .interaction(&[DRAGON])
        .battlefield(P0, &[PLAINS, PLAINS, DRAGON])
        .permanents(
            P0,
            &[Permanent::new(DANE).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            ME.activates(DANE, 0),
            ME.has(Zone::Graveyard, DRAGON, 1),
            Resolve,
            ME.controls(DANE, 0),
            ME.pt(DRAGON, 6, 6),
        ]),
    Scenario::new("The Ever-Changing 'Dane changes again from a copy")
        .interaction(&[DRAGON])
        .battlefield(P0, &[DANE, PLAINS, PLAINS, DRAGON, BEARS])
        .actions(&[
            ME.activates(DANE, 0),
            ME.picks(DRAGON),
            Resolve,
            ME.pt(DRAGON, 5, 5),
            ME.activates_granted(DRAGON, 0),
            Resolve,
            ME.controls(DRAGON, 0),
            ME.pt(BEARS, 2, 2),
        ]),
];

const LEGENDS: &[Scenario] = &[
    Scenario::new("The Peregrine Dynamo copies an ability of another legendary source")
        .interaction(&[ARCANIS])
        .battlefield(P0, &[DYNAMO, ARCANIS, ISLAND])
        .library(P0, &[ISLAND; 7])
        .actions(&[
            ME.activates(ARCANIS, 0),
            ME.activates(DYNAMO, 0),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 6),
        ]),
    Scenario::new("The Peregrine Dynamo can't target an ability of a source that isn't legendary")
        .interaction(&[TIM])
        .battlefield(P0, &[DYNAMO, TIM, ISLAND])
        .actions(&[
            ME.activates(TIM, 0),
            ME.targets_player(THEM),
            // No priority stops here for the Dynamo, which has nothing to target.
            Resolve,
            THEM.life(19),
            ME.tapped(DYNAMO, 0),
        ]),
    Scenario::new("The Peregrine Dynamo can't target a commander's ability")
        .interaction(&[ARCANIS])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[])
        .commander(P0, ARCANIS)
        .command_zone(P1, &[props::FLIER.card])
        .command_zone(P2, &[BEARS])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[PLAINS; 6])
        .library(P2, &[SWAMP; 6])
        .battlefield(
            P0,
            &[DYNAMO, ARCANIS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .actions(&[ME.activates(ARCANIS, 0), ME.can_activate(DYNAMO, false)]),
    Scenario::new("The Peregrine Dynamo can't target an opponent's ability")
        .interaction(&[ARCANIS])
        .battlefield(P0, &[DYNAMO, ISLAND])
        .battlefield(P1, &[ARCANIS])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            THEM.activates(ARCANIS, 0),
            // No priority stops here for the Dynamo, which has nothing to target.
            THEM.has_cards(Zone::Hand, 3),
            ME.tapped(DYNAMO, 0),
        ]),
];

/// The scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VERRAK, REPAID),
    (MAGUS, WITH_X),
    (SHAMAN, NEXT_SPELL),
    (STANGG, TWINS),
    (STANGG, DOUBLED),
    (DANE, SHAPES),
    (DYNAMO, LEGENDS),
];
