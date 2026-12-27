//! Playing with the top card of a library revealed ([`PlayerRules::TOP_CARD_REVEALED`], CR 401.5):
//! every player knows the top card, each new top is revealed in turn (including between draws of
//! a multi-card draw), a card already known to its controller is still revealed to opponents,
//! shuffling hides the old top card, a card put on top by an effect is revealed, and a new top
//! card exposed while casting a spell from the top waits until the spell becomes cast.

use vellum_card::SpecIx;
use vellum_card::effect::build::{
    draw, gain_life, if_then, lose_life, may, put_into_graveyard, put_into_library, reveal,
    sequence, shuffle, those, top_of_library, you,
};
use vellum_card::prelude::{
    Ability, CardDef, Condition, Face, Filter, Governed, LibraryPosition, ManaCost, Objects,
    PlayerRules, Players, Replacement, RuleChange, TargetKind, TargetSpec, Types, When, card,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Pending, Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// "Play with the top card of your library revealed."
static REVEALER: CardDef = card(
    "Test Revealer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        })])],
);

/// "You may look at the top card of your library any time."
static LOOKER: CardDef = card(
    "Test Looker",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 3)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        })])],
);

/// "Play with the top card of your library revealed." + "You may cast spells from the top of
/// your library." Used to reach CR 401.5's mid-cast top-card change.
static FUTURE_SIGHT: CardDef = card(
    "Test Future Sight",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])],
);

/// "Players play with the top card of their libraries revealed."
static ALL_REVEAL: CardDef = card(
    "Test All Reveal",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        })])],
);

/// Free sorcery: "Draw two cards."
static DRAW_TWO: CardDef = card(
    "Test Draw Two",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&draw(Players::You, 2))])],
);

/// Free sorcery: "Shuffle your library."
static SHUFFLE: CardDef = card(
    "Test Shuffle",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&shuffle(Players::You))])],
);

/// Free sorcery: "Put target creature on top of its owner's library."
static PUT_ON_TOP: CardDef = card(
    "Test Put On Top",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )])
            .effect(&put_into_library(
                Objects::Target(SpecIx::new(0)),
                LibraryPosition::Top,
            ))])],
);

/// Free sorcery that targets a creature and gains 1 life, so casting it pauses in
/// `Pending::Casting` to choose a target.
static TARGET_CREATURE: CardDef = card(
    "Test Target Creature",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )])
            .effect(&gain_life(Players::You, 1))])],
);

/// "Each player reveals the top card of their library. You may put the revealed cards into
/// their owners' graveyards. If you don't, each player draws a card."
static REVEAL_GROUP: CardDef = card(
    "Test Reveal Group",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            reveal(top_of_library(&Players::EachPlayer, 1)),
            may(you(), &put_into_graveyard(those())),
            if_then(
                Condition::Not(&Condition::Did),
                &draw(Players::EachPlayer, 1),
            ),
        ]))])],
);

/// "If this would be put into a graveyard from anywhere, shuffle it into its owner's
/// library instead."
static STAYER: CardDef = card(
    "Test Stayer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::replacing(&Replacement::this_shuffled_instead(
            vellum_card::Zone::Graveyard,
        ))
        .everywhere()])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &REVEALER,
    &LOOKER,
    &FUTURE_SIGHT,
    &ALL_REVEAL,
    &DRAW_TWO,
    &SHUFFLE,
    &PUT_ON_TOP,
    &TARGET_CREATURE,
    &REVEAL_GROUP,
    &STAYER,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Revealer"),
    (2, "Test Looker"),
    (2, "Test Future Sight"),
    (2, "Test All Reveal"),
    (2, "Test Draw Two"),
    (2, "Test Shuffle"),
    (2, "Test Put On Top"),
    (2, "Test Target Creature"),
    (2, "Test Reveal Group"),
    (2, "Test Stayer"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn top(g: &Game, player: Seat) -> Slot {
    *g.s.library(player).last().expect("a library card")
}

/// Puts an unknown card of `player`'s named `name` on top of their library.
fn unknown_on_top(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot =
        *g.s.library(player)
            .iter()
            .find(|&&slot| {
                g.s.definition_name(&g.t, slot) == name
                    && !g.s.knows(g.me, slot)
                    && !g.s.knows(g.them, slot)
            })
            .unwrap_or_else(|| panic!("no unknown {name} left in the library"));
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Library,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    slot
}

#[test]
fn the_revealed_top_card_is_known_to_every_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = unknown_on_top(&mut g, me, "Test Bear");
    let theirs = top(&g, them);
    g.decide();
    assert!(!g.s.knows(me, mine));
    assert!(!g.s.knows(them, mine));
    let known = |g: &Game| (g.s.knows(me, theirs), g.s.knows(them, theirs));
    let before = known(&g);

    g.give(me, "Test Revealer", Zone::Battlefield);
    g.decide();
    assert!(g.s.knows(me, mine));
    assert!(g.s.knows(them, mine), "opponent must know the revealed top");
    assert_eq!(known(&g), before, "the opponent's top card is not revealed");
}

#[test]
fn a_top_card_already_known_to_its_controller_is_still_revealed_to_opponents() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.on_top(me, "Test Bear");
    g.give(me, "Test Looker", Zone::Battlefield);
    g.decide();
    assert!(g.s.knows(me, mine));
    assert!(!g.s.knows(them, mine));

    g.give(me, "Test Revealer", Zone::Battlefield);
    g.decide();
    assert!(g.s.knows(me, mine));
    assert!(
        g.s.knows(them, mine),
        "opponent must learn a top card already known to its controller"
    );
}

#[test]
fn the_revealed_top_stops_being_known_when_shuffled_away() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Revealer", Zone::Battlefield);
    let old_top = unknown_on_top(&mut g, me, "Test Bear");
    let first_shuffle = g.give(me, "Test Shuffle", Zone::Hand);
    g.decide();
    assert!(g.s.knows(me, old_top) && g.s.knows(them, old_top));

    // Shuffle until old_top is no longer on top (at most a few tries).
    let mut spell = first_shuffle;
    for _ in 0..8 {
        g.pick(cast(spell));
        g.pass_both();
        spell = g.give(me, "Test Shuffle", Zone::Hand);
        g.decide();
        if top(&g, me) != old_top {
            break;
        }
    }
    let new_top = top(&g, me);
    assert_ne!(new_top, old_top);
    assert!(!g.s.knows(me, old_top), "shuffled card is hidden again");
    assert!(!g.s.knows(them, old_top), "shuffled card is hidden again");
    assert!(g.s.knows(me, new_top), "new top card is revealed");
    assert!(g.s.knows(them, new_top), "new top card is revealed");
}

#[test]
fn a_card_put_on_top_by_an_effect_is_revealed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, "Test Revealer", Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let spell = g.give(me, "Test Put On Top", Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(bear);
    g.pass_both();
    g.decide();

    assert_eq!(top(&g, me), bear);
    assert!(g.s.knows(me, bear));
    assert!(g.s.knows(them, bear));
}

#[test]
fn drawing_two_cards_reveals_each_card_in_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Revealer", Zone::Battlefield);
    let third = unknown_on_top(&mut g, me, "Test Land");
    let second = unknown_on_top(&mut g, me, "Test Bear");
    let first = unknown_on_top(&mut g, me, "Test Bear");
    let spell = g.give(me, "Test Draw Two", Zone::Hand);
    g.decide();
    assert!(g.s.knows(them, first));
    assert!(!g.s.knows(them, second));
    assert!(!g.s.knows(them, third));

    g.pick(cast(spell));
    g.pass_both();
    g.decide();

    assert_eq!(g.s.object(first).zone(), Zone::Hand);
    assert_eq!(g.s.object(second).zone(), Zone::Hand);
    assert_eq!(top(&g, me), third);
    assert!(g.s.knows(them, first), "first drawn card was revealed");
    assert!(
        g.s.knows(them, second),
        "second drawn card was revealed as it became the top card"
    );
    assert!(g.s.knows(me, third) && g.s.knows(them, third));
}

/// The first draw changes a creature's power before the next card is revealed.
#[test]
fn drawing_two_reveals_the_second_card_while_a_creature_counts_the_hand() {
    use vellum_card::{Amount, LayerSpec, Modification};

    const HAND: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::You,
        filter: Filter::Any,
    });
    static CREATURE: CardDef = card(
        "Test Scholar",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(&HAND, &HAND)],
            })])],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &REVEALER, &CREATURE, &DRAW_TWO]);
    let deck = &[
        (37, LAND.name),
        (1, REVEALER.name),
        (1, CREATURE.name),
        (1, DRAW_TWO.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.give(me, REVEALER.name, Zone::Battlefield);
    let creature = g.give(me, CREATURE.name, Zone::Battlefield);
    let spell = g.give(me, DRAW_TWO.name, Zone::Hand);
    let second = unknown_on_top(&mut g, me, LAND.name);
    unknown_on_top(&mut g, me, LAND.name);
    g.pick(cast(spell));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(second).zone(), Zone::Hand);
    assert!(g.s.knows(g.them, second));
    assert_eq!(g.s.derived(creature).power, 3);
}

#[test]
fn the_first_draw_can_end_the_reveal_before_the_second_draw() {
    use vellum_card::effect::build::hand_of;
    use vellum_card::{Amount, Comparison, Condition};

    // Play with the top card revealed only while your hand is empty.
    static EMPTY_HAND: CardDef = card(
        "Test Empty Hand",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
                when: When::AsUsual,
            })
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &EMPTY_HAND, &DRAW_TWO]);
    let mut g = Game::with(
        &TABLE,
        &[(20, LAND.name), (1, EMPTY_HAND.name), (1, DRAW_TWO.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    g.give(me, EMPTY_HAND.name, Zone::Battlefield);
    let spell = g.give(me, DRAW_TWO.name, Zone::Hand);
    let second = unknown_on_top(&mut g, me, LAND.name);
    let first = unknown_on_top(&mut g, me, LAND.name);
    g.pick(cast(spell));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(first).zone(), Zone::Hand);
    assert_eq!(g.s.object(second).zone(), Zone::Hand);
    assert!(g.s.knows(them, first));
    assert!(!g.s.knows(them, second));
}

#[test]
fn new_top_card_waits_until_spell_cast_from_top_is_cast() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Future Sight", Zone::Battlefield);
    let bear_a = g.give(me, "Test Bear", Zone::Battlefield);
    let _bear_b = g.give(them, "Test Bear", Zone::Battlefield);
    let next = unknown_on_top(&mut g, me, "Test Land");
    let spell = unknown_on_top(&mut g, me, "Test Target Creature");
    g.decide();
    assert!(g.s.knows(me, spell) && g.s.knows(them, spell));
    assert!(!g.s.knows(me, next) && !g.s.knows(them, next));

    // Begin casting the spell from the top of the library: it moves to the stack and pauses
    // in Pending::Casting to choose between the two Bears.
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(matches!(g.s.pending(), Pending::Casting(_)));
    assert_eq!(top(&g, me), next);
    assert!(
        !g.s.knows(me, next) && !g.s.knows(them, next),
        "CR 401.5: new top card is not revealed while the spell is still being cast"
    );

    // Finish choosing the target so the spell becomes cast (and resolves, since neither player
    // has a response).
    g.pick_object(bear_a);
    g.decide();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert!(g.s.knows(me, next) && g.s.knows(them, next));
}

#[test]
fn all_players_reveal_top_card_with_each_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.on_top(me, "Test Bear");
    let theirs = g.on_top(them, "Test Bear");
    g.give(me, "Test All Reveal", Zone::Battlefield);
    g.decide();
    assert!(g.s.knows(me, mine) && g.s.knows(them, mine));
    assert!(g.s.knows(me, theirs) && g.s.knows(them, theirs));
}

#[test]
fn draw_then_lose_life_refreshes_dirty_layers() {
    use vellum_card::{Amount, LayerSpec, Modification};

    const HAND: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::You,
        filter: Filter::Any,
    });
    static CREATURE: CardDef = card(
        "Test Hand Scaled",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(&HAND, &HAND)],
            })])],
    );
    static DRAW_AND_LOSE: CardDef = card(
        "Test Draw And Lose",
        &[Face::EMPTY
            .cost(ManaCost::NONE)
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                draw(Players::You, 1),
                lose_life(Players::You, 1),
            ]))])],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &REVEALER, &CREATURE, &DRAW_AND_LOSE]);
    let deck = &[
        (37, LAND.name),
        (1, REVEALER.name),
        (1, CREATURE.name),
        (1, DRAW_AND_LOSE.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.give(me, REVEALER.name, Zone::Battlefield);
    let scaled = g.give(me, CREATURE.name, Zone::Battlefield);
    let spell = g.give(me, DRAW_AND_LOSE.name, Zone::Hand);
    let drawn = unknown_on_top(&mut g, me, LAND.name);
    let life_before = g.s.player(me).life();

    g.pick(cast(spell));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.player(me).life(), life_before - 1);
    assert_eq!(g.s.object(drawn).zone(), Zone::Hand);
    assert_eq!(g.s.derived(scaled).power, 2);
}

#[test]
fn saying_yes_draws_no_card_though_every_move_is_replaced() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, "Test Reveal Group", Zone::Hand);
    unknown_on_top(&mut g, me, "Test Stayer");
    unknown_on_top(&mut g, them, "Test Stayer");
    g.decide();
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    g.pick(Opt::Yes);

    for player in [me, them] {
        assert_eq!(g.s.zone(ZoneKey::Of(player, Zone::Hand)).count(), 0);
        // Only the resolved sorcery is in a graveyard.
        let buried = crate::fixture_slots(g.s.zone(ZoneKey::Of(player, Zone::Graveyard)));
        assert!((buried.into_iter()).all(|slot| g.s.definition_name(&g.t, slot) != "Test Stayer"));
    }
}
