//! "Look at the top three cards of your library. Then you may sacrifice a creature. If you do, you
//! may put a creature card from among those cards onto the battlefield": the pick is among the
//! cards that were looked at (`Taken::ChooseLooked`), and never among those that a shuffle since
//! has put on top ([CR 701.20d]): "If cards in a player's library are shuffled or otherwise
//! reordered, any revealed cards that are reordered stop being revealed and become new objects."
//!
//! [CR 701.20d]: https://yawgatog.com/resources/magic-rules/#R70120d

use vellum_card::effect::build::{
    choose_from_looked, creature, destroy, dig_looking, if_else, if_you_do, look_at, may,
    permanents, reveal_until, sacrifice_chosen, sequence, top_of_library, you,
};
use vellum_card::prelude::{
    Ability, Amount, CardDef, Choose, Comparison, Cost, CostAction, CostPart, Effect, Face, Filter,
    LibraryOrder, LibraryRest, ManaCost, Players, PutTo, Replacement, Stat, StatValue, Taken,
    Types, card,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

static CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: creature(),
    to: PutTo::Battlefield { tapped: false },
    different: None,
};
const REST: LibraryRest = LibraryRest::Bottom(LibraryOrder::Random);

static RITUAL: CardDef = card(
    "Test Looking Ritual",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 3)),
            may(you(), &sacrifice_chosen(you(), creature(), 1)),
            if_else(
                if_you_do(),
                &choose_from_looked(you(), 3, &CREATURE, REST),
                &dig_looking(you(), Amount::Fixed(3), Taken::None, REST),
            ),
        ]))])],
);
static BEAR: CardDef = card(
    "Test Looked Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
/// "If this creature would be put into a graveyard from anywhere, reveal it and shuffle it into
/// its owner's library instead."
static COLOSSUS: CardDef = card(
    "Test Looked Colossus",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(9, 9)
        .abilities(&[
            Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &RITUAL, &BEAR, &COLOSSUS]);
/// A creature is on top after a shuffle more often than not.
const DECK: &Decklist = &[
    (8, "Test Land"),
    (2, "Test Looking Ritual"),
    (40, "Test Looked Bear"),
    (4, "Test Looked Colossus"),
];

/// Sacrifices a creature called `fodder` with a bear among the top three cards, and answers every
/// question with its last option but a yes or no, which is yes. The bear, how many creatures the
/// player then controls, and whether they were asked for one.
fn sacrifice(fodder: &str) -> (Game, Slot, usize, bool) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let ritual = g.give(me, RITUAL.name, Zone::Battlefield);
    g.give(me, fodder, Zone::Battlefield);
    g.on_top(me, LAND.name);
    g.on_top(me, LAND.name);
    let bear = g.on_top(me, BEAR.name);
    g.pick(Opt::Activate {
        slot: ritual,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    let mut questions = 0;
    while g.is_paused() {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
        questions += 1;
        g.choose(Choice(0));
    }
    let creatures = (g.s.battlefield().iter())
        .filter(|&&slot| slot != ritual && g.s.controller(slot) == me)
        .count();
    (g, bear, creatures, questions > 1)
}

#[test]
fn a_creature_among_the_cards_looked_at_enters() {
    let (g, bear, creatures, asked) = sacrifice(BEAR.name);
    assert!(asked);
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    assert_eq!(creatures, 1);
}

#[test]
fn a_shuffle_after_the_look_leaves_nothing_to_take() {
    let (_, _, creatures, asked) = sacrifice(COLOSSUS.name);
    assert!(!asked, "none of the cards looked at can be found");
    assert_eq!(creatures, 0);
}

#[test]
fn looking_at_another_players_top_cards_hides_the_new_order_from_the_owner() {
    use vellum_card::effect::build::target_player;
    use vellum_card::prelude::TargetSpec;

    static SEER: CardDef = card(
        "Test Library Seer",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::activated(Cost::NONE)
                .target(&TargetSpec::player())
                .effect(&Effect::Dig {
                    player: you(),
                    library: Some(&target_player()),
                    look: Amount::Fixed(3),
                    take: Taken::None,
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Top,
                })])],
    );
    static SEER_CARDS: CardTable = CardTable::new(&[&LAND, &SEER, &BEAR]);
    const SEER_DECK: &Decklist = &[
        (8, "Test Land"),
        (2, "Test Library Seer"),
        (40, "Test Looked Bear"),
    ];
    let mut g = Game::with(&SEER_CARDS, SEER_DECK, Profile::EXACT);
    let me = g.me;
    let opp = g.them;
    let land = g.on_top(opp, LAND.name);
    let bear = g.on_top(opp, BEAR.name);
    let seer_card = g.on_top(opp, SEER.name);
    // Suppose the opponent already knew all three cards on top (e.g. from an earlier scry).
    let mut sink = crate::facade::replacement::event::Sink::off();
    for card in [land, bear, seer_card] {
        g.s.look(
            &mut sink,
            opp,
            crate::facade::bitboard::Bitboard::single(card),
        );
    }
    assert!(g.s.knows(opp, land) && g.s.knows(opp, bear) && g.s.knows(opp, seer_card));
    let seer = g.give(me, SEER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: seer,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    // Target the opponent.
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
    let opp_choice = super::cast::index_of(&d, Opt::Player(opp)).expect("opponent target option");
    g.choose(opp_choice);
    g.pass_both();
    while g.is_paused() {
        let d = g.current();
        assert_eq!(d.player, me, "the looker arranges the opponent's library");
        g.choose(Choice(0));
    }
    assert!(
        !g.s.knows(opp, land) && !g.s.knows(opp, bear) && !g.s.knows(opp, seer_card),
        "owner must forget the order after another player rearranges them"
    );
}

/// "... with mana value X or less, where X is this creature's power."
static WITHIN_POWER: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
    to: PutTo::Hand { reveal: false },
    different: None,
};
static DIG_WITHIN_POWER: Effect =
    dig_looking(you(), Amount::Fixed(3), Taken::Choose(&WITHIN_POWER), REST);
static FLAMESEER: CardDef = card(
    "Test Looked Flameseer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 3)
        .abilities(&[Ability::activated(Cost::NONE).effect(&DIG_WITHIN_POWER)])],
);
/// The same look once the creature has left: its last known power counts (CR 608.2h).
static PARTING_SEER: CardDef = card(
    "Test Looked Parting Seer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 3)
        .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::This(
            CostAction::Sacrifice,
        )]))
        .effect(&DIG_WITHIN_POWER)])],
);
static CHEAP: CardDef = card(
    "Test Looked Cheap Idol",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(2))],
);
static DEAR: CardDef = card(
    "Test Looked Dear Idol",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(3))],
);

static SEEKING: CardTable = CardTable::new(&[&LAND, &FLAMESEER, &PARTING_SEER, &CHEAP, &DEAR]);
const SEEKING_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Looked Flameseer"),
    (2, "Test Looked Parting Seer"),
    (4, "Test Looked Cheap Idol"),
    (4, "Test Looked Dear Idol"),
];

/// Activates `seer`'s look at a dear card, a cheap one and a land, taking what it is offered.
/// Whether each of the two nonland cards reached the hand.
fn look_within_power(seer: &str) -> (bool, bool) {
    let mut g = Game::with(&SEEKING, SEEKING_DECK, Profile::EXACT);
    let me = g.me;
    let seer = g.give(me, seer, Zone::Battlefield);
    g.on_top(me, LAND.name);
    let cheap = g.on_top(me, CHEAP.name);
    let dear = g.on_top(me, DEAR.name);
    g.pick(Opt::Activate {
        slot: seer,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    while g.is_paused() {
        g.choose(Choice(0));
    }
    let held = |slot| g.s.object(slot).zone() == Zone::Hand;
    (held(cheap), held(dear))
}

#[test]
fn a_looked_at_card_within_the_sources_power_can_be_taken() {
    assert_eq!(look_within_power(FLAMESEER.name), (true, false));
}

#[test]
fn a_source_that_left_offers_cards_by_its_last_known_power() {
    assert_eq!(look_within_power(PARTING_SEER.name), (true, false));
}

#[test]
fn revealing_until_a_card_within_the_sources_power_passes_the_dearer_ones() {
    static WITHIN: Effect = reveal_until(
        you(),
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
        ]),
    );
    static REVEALER: CardDef = card(
        "Test Looked Revealer",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(2, 3)
            .abilities(&[Ability::activated(Cost::NONE).effect(&WITHIN)])],
    );
    static REVEALING: CardTable = CardTable::new(&[&LAND, &REVEALER, &CHEAP, &DEAR]);
    const REVEALING_DECK: &Decklist = &[
        (20, "Test Land"),
        (2, "Test Looked Revealer"),
        (4, "Test Looked Cheap Idol"),
        (4, "Test Looked Dear Idol"),
    ];
    let mut g = Game::with(&REVEALING, REVEALING_DECK, Profile::EXACT);
    let me = g.me;
    let revealer = g.give(me, REVEALER.name, Zone::Battlefield);
    let below = g.on_top(me, LAND.name);
    let cheap = g.on_top(me, CHEAP.name);
    let dear = g.on_top(me, DEAR.name);
    g.pick(Opt::Activate {
        slot: revealer,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    let them = g.them;
    assert!(g.s.knows(them, dear) && g.s.knows(them, cheap));
    assert!(
        !g.s.knows(them, below),
        "the reveal stops at the cheap card"
    );
}

/// "Destroy each creature with power less than this creature's power." It names the creatures
/// without targeting them.
static CULL_WEAKER: Effect = destroy(permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
])));

#[test]
fn creatures_named_without_targets_are_compared_with_the_sources_power() {
    static CULLER: CardDef = card(
        "Test Looked Culler",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(3, 3)
            .abilities(&[Ability::activated(Cost::NONE).effect(&CULL_WEAKER)])],
    );
    static SMALL: CardDef = card(
        "Test Looked Small Bear",
        &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
    );
    static EQUAL: CardDef = card(
        "Test Looked Equal Bear",
        &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
    );
    static CULLING: CardTable = CardTable::new(&[&LAND, &CULLER, &SMALL, &EQUAL]);
    const CULLING_DECK: &Decklist = &[
        (20, "Test Land"),
        (2, "Test Looked Culler"),
        (2, "Test Looked Small Bear"),
        (2, "Test Looked Equal Bear"),
    ];
    let mut g = Game::with(&CULLING, CULLING_DECK, Profile::EXACT);
    let me = g.me;
    let culler = g.give(me, CULLER.name, Zone::Battlefield);
    let small = g.give(me, SMALL.name, Zone::Battlefield);
    let equal = g.give(me, EQUAL.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: culler,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    assert_eq!(g.s.object(small).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(equal).zone(), Zone::Battlefield);
}
