//! What happens instead of an event: twice as many cards milled as damage would be dealt
//! ([`vellum_card::Rewrite::PreventAndMillTimes`]), other tokens than an effect would create
//! ([`vellum_card::Rewrite::MayCreateInstead`], [`vellum_card::Rewrite::CreateInstead`]), and what a player does the next time they would
//! draw ([`vellum_card::Effect::ReplaceNextDraw`]). And a counter of each kind among some
//! permanents ([`vellum_card::CounterChoice::PutEachKindAmong`]).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ANGEL: &str = names::ANGEL_OF_SUFFERING;
const JINNIE: &str = names::JINNIE_FAY_JETMIRS_SECOND;
const URABRASK: &str = names::URABRASK_HERETIC_PRAETOR;
const PETS: &str = names::EXOTIC_PETS;
const BOLT: &str = names::LIGHTNING_BOLT;
const BALOTH: &str = names::FRENZIED_BALOTH;
const ALARM: &str = names::RAISE_THE_ALARM;
const HERO: &str = names::HERO_OF_BLADEHOLD;
const RECALL: &str = names::ANCESTRAL_RECALL;
const BEARS: &str = names::GRIZZLY_BEARS;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const CAT: &str = "Cat Token";
const DOG: &str = "Dog Token";
const FISH: &str = "Fish Token";
const SOLDIER: &str = "Soldier Token";
const ANGEL_TOKEN: &str = "Angel Token";
const VISITATION: &str = names::DIVINE_VISITATION;
const ARNA: &str = names::ARNA_KENNERUD_SKYCAPTAIN;
const BLADE: &str = names::BLADE_OF_THE_ONI;
const SPLITTER: &str = names::BONESPLITTER;
const SWAMP: &str = names::SWAMP;

/// "If damage would be dealt to you, prevent that damage and mill twice that many cards."
/// ([CR 615.5]): "the rest of the effect takes place immediately afterward."
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
const MILLED_TWICE: &[Scenario] = &[
    Scenario::new("Angel of Suffering prevents three damage and mills six cards")
        .interaction(&[BOLT])
        .battlefield(P0, &[ANGEL, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND; 8])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has(Zone::Graveyard, ISLAND, 6),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Angel of Suffering mills all of a library with too few cards")
        .interaction(&[BOLT])
        .battlefield(P0, &[ANGEL, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has(Zone::Graveyard, ISLAND, 4),
        ]),
    Scenario::new("Angel of Suffering prevents no damage to an opponent")
        .interaction(&[BOLT])
        .battlefield(P0, &[ANGEL, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P1, &[ISLAND; 8])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
    // The player dealt the damage chooses which applies (see CR 616.1), and the other then has no
    // damage left to prevent.
    Scenario::new("a player orders The Mindskinner's prevention and Angel of Suffering's")
        .interaction(&[BOLT, names::THE_MINDSKINNER])
        .battlefield(P0, &[names::THE_MINDSKINNER, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[ANGEL])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ANGEL),
            THEM.life(20),
            THEM.has(Zone::Graveyard, ISLAND, 6),
        ]),
    // CR 615.12: "any additional effects they have will take place."
    Scenario::new("damage that can't be prevented is dealt, and Angel of Suffering mills")
        .interaction(&[BALOTH])
        .battlefield(P0, &[BALOTH])
        .permanents(P1, &[Permanent::new(ANGEL).tapped()])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BALOTH),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            THEM.has(Zone::Graveyard, ISLAND, 6),
        ]),
];

/// "If you would create one or more tokens, you may instead create that many ...", with what else
/// the effect says of the tokens unchanged.
const OTHER_TOKENS: &[Scenario] = &[
    Scenario::new("Jinnie Fay turns two Soldiers into two Cats")
        .interaction(&[ALARM])
        .battlefield(P0, &[JINNIE, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            ME.chooses_token(CAT),
            ME.controls(CAT, 2),
            ME.token_pt(CAT, 2, 2),
            ME.controls(SOLDIER, 0),
        ]),
    Scenario::new("Jinnie Fay offers the Soldier, a Cat and a Dog")
        .interaction(&[ALARM])
        .battlefield(P0, &[JINNIE, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[ME.casts(ALARM), Resolve, ME.deciding(DecisionKind::Mode, 3)]),
    Scenario::new("Jinnie Fay may keep the tokens an effect would create")
        .interaction(&[ALARM])
        .battlefield(P0, &[JINNIE, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.chooses_token(SOLDIER),
            ME.controls(SOLDIER, 2),
            ME.controls(CAT, 0),
            ME.controls(DOG, 0),
        ]),
    Scenario::new("Dogs created instead of attacking Soldiers are tapped and attacking")
        .interaction(&[HERO, BOLT])
        // Something to cast, so the game stops during combat.
        .battlefield(P0, &[JINNIE, HERO, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HERO),
            ME.done_attacking(),
            Action::order_trigger(P0, HERO, 0),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(2),
            Resolve,
            ME.chooses_token(DOG),
            ME.attacking(DOG, 2),
            ME.tapped(DOG, 2),
        ]),
    Scenario::new("an opponent's tokens are not Jinnie Fay's to replace")
        .interaction(&[ALARM])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .battlefield(P1, &[JINNIE])
        .actions(&[ME.casts(ALARM), Resolve, ME.controls(SOLDIER, 2)]),
    Scenario::new("a doubled token event asks once and makes four Cats")
        .interaction(&[ALARM, names::ANOINTED_PROCESSION])
        .battlefield(P0, &[JINNIE, names::ANOINTED_PROCESSION, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.chooses_token(CAT),
            ME.controls(CAT, 4),
        ]),
    // "Those tokens plus a 1/1 green Frog creature token": before Jinnie Fay's replacement the
    // Frog becomes a Cat too, and after it stays a Frog (see CR 616.1f).
    Scenario::new("the token another effect adds first becomes a Cat too")
        .interaction(&[ALARM, names::QUINA_QU_GOURMET])
        .battlefield(P0, &[JINNIE, names::QUINA_QU_GOURMET, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.picks(names::QUINA_QU_GOURMET),
            ME.chooses_token(CAT),
            ME.controls(CAT, 3),
            ME.controls("Frog Token", 0),
        ]),
    Scenario::new("the token another effect adds afterwards stays as it is")
        .interaction(&[ALARM, names::QUINA_QU_GOURMET])
        .battlefield(P0, &[JINNIE, names::QUINA_QU_GOURMET, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.picks(JINNIE),
            ME.chooses_token(CAT),
            ME.controls(CAT, 2),
            ME.controls("Frog Token", 1),
        ]),
];

/// "The next time they would draw a card this turn, instead they exile the top card of their
/// library. They may play it this turn." ([CR 614.6]): "If an event is replaced, it never happens."
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
const NEXT_DRAW: &[Scenario] = &[
    Scenario::new("Urabrask replaces the draw of an opponent's draw step, and they play the card")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[URABRASK])
        // The Mountain lets them cast it, so the game stops there.
        .hand(P1, &[BOLT])
        .library(P1, &[MOUNTAIN, ISLAND, ISLAND])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Exile, 1),
            THEM.has_cards(Zone::Library, 2),
            THEM.plays(MOUNTAIN),
            THEM.controls(MOUNTAIN, 1),
        ]),
    Scenario::new("Urabrask replaces the first of three cards an opponent draws")
        .interaction(&[RECALL])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[URABRASK])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[RECALL])
        .library(P1, &[PLAINS; 6])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            THEM.casts(RECALL),
            THEM.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            THEM.has(Zone::Hand, PLAINS, 2),
            // The one use is spent, so the draw step's draw is a draw.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has(Zone::Hand, PLAINS, 3),
            THEM.has_cards(Zone::Exile, 1),
        ]),
    // Each effect replaces one of the three draws.
    Scenario::new("two copies of Urabrask's ability replace two draws")
        .interaction(&[RECALL, names::STRIONIC_RESONATOR])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[URABRASK, names::STRIONIC_RESONATOR, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[RECALL])
        .library(P1, &[PLAINS; 6])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            THEM.passes(),
            ME.activates(names::STRIONIC_RESONATOR, 0),
            Resolve,
            Resolve,
            Resolve,
            THEM.casts(RECALL),
            THEM.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    // See CR 614.11: "These effects are applied even if no cards could be drawn".
    Scenario::new("Urabrask replaces a draw from an empty library, and nobody loses for it")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[URABRASK])
        .library(P1, &[])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.has_cards(Zone::Library, 0),
            THEM.has_cards(Zone::Exile, 0),
            THEM.has_cards(Zone::Hand, 0),
        ]),
];

/// "For each kind of counter among creatures you control, put a counter of that kind on either of
/// those tokens" ([CR 608.2d]): "the player announces these while applying the effect."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
const EACH_KIND: &[Scenario] = &[
    Scenario::new("Exotic Pets puts one counter of each kind, both on one Fish")
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 3),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(names::HILL_GIANT).counters(CounterKind::Shield, 1),
                Permanent::new(PLAINS),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[PETS])
        .actions(&[
            ME.casts(PETS),
            Resolve,
            // Two like Fish are one choice for the first counter and two for the second.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(FISH),
            ME.controls(FISH, 2),
            ME.counters(FISH, CounterKind::PlusOne, 1),
            ME.counters(FISH, CounterKind::Shield, 1),
        ]),
    Scenario::new("Exotic Pets asks where the second kind of counter goes")
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(BEARS).counters(CounterKind::Shield, 1),
                Permanent::new(PLAINS),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[PETS])
        .actions(&[
            ME.casts(PETS),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
        ]),
    Scenario::new("Exotic Pets puts no counter where your creatures have none")
        .battlefield(P0, &[BEARS, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[PETS])
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::Shield, 1)],
        )
        .actions(&[
            ME.casts(PETS),
            Resolve,
            ME.controls(FISH, 2),
            ME.counters(FISH, CounterKind::Shield, 0),
        ]),
];

/// "That many 4/4 white Angel creature tokens ... are created instead", beside other effects on
/// the same tokens.
const CREATED_INSTEAD: &[Scenario] = &[
    // The order of "are created instead" and "you may instead create" is the player's
    // (CR 616.1).
    Scenario::new("Divine Visitation applied first leaves Jinnie Fay to make Cats")
        .interaction(&[ALARM, JINNIE])
        .battlefield(P0, &[VISITATION, JINNIE, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, VISITATION),
            ME.chooses_token(CAT),
            ME.controls(CAT, 2),
            ME.controls(ANGEL_TOKEN, 0),
        ]),
    // Only creature tokens are replaced, so the copy of an Equipment is still created attached.
    Scenario::new("Divine Visitation leaves a copied Equipment attached")
        .interaction(&[SPLITTER, ARNA, BLADE])
        .battlefield(
            P0,
            &[
                VISITATION, ARNA, BEARS, SPLITTER, BLADE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .actions(&[
            ME.activates(SPLITTER, 1),
            ME.targets(BEARS),
            Resolve,
            ME.activates(BLADE, 1),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Resolve,
            ME.controls(ANGEL_TOKEN, 1),
            ME.pt(BEARS, 9, 5),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANGEL, MILLED_TWICE),
    (JINNIE, OTHER_TOKENS),
    (URABRASK, NEXT_DRAW),
    (PETS, EACH_KIND),
    (VISITATION, CREATED_INSTEAD),
];
