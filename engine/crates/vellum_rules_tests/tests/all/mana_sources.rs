//! Mana counted by what made it (`Amount::ManaSpentFrom`), as "for each mana from a Cave spent
//! to cast it" ([CR 106.3]): "the source of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::effect::build::{destroy, target, you};
use vellum_card::{
    Ability, Added, AlsoPays, Amount, CardDef, Comparison, Condition, Cost, CostPart, Effect, Face,
    Filter, Keywords, LayerSpec, ManaChange, ManaColor, ManaRestriction, ManaSet, Modification,
    Objects, PlayerRules, Replacement, Subtype, Subtypes, Tapped, TargetSpec, Trigger, Types,
    ZoneSet, card, mana,
};
use vellum_kernel::mana_memory::Keeps;

use super::cast::{Game, ISLAND, cast};
use super::events::resolve_all;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

const CAVE_MANA: Amount = Amount::ManaSpentFrom {
    objects: Objects::This,
    from: Subtype::Cave,
};

const GAIN: Effect = Effect::GainLife {
    player: you(),
    amount: CAVE_MANA,
};

/// {2}{W}: "When this enters, you gain 1 life for each mana from a Cave spent to cast it."
static COUNTER: CardDef = card(
    "Test Cave Counter",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&GAIN)])],
);

/// {2}{W}: "You may have this enter as a copy of any enchantment on the battlefield."
static COPIER: CardDef = card(
    "Test Copier",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::ENCHANTMENT),
            None,
        ))])],
);

/// {1}, and it counts nothing.
static PLAIN: CardDef = card(
    "Test Plain Spell",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

/// {0}: "Destroy target enchantment."
static ANSWER: CardDef = card(
    "Test Answer",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
            .effect(&destroy(target()))])],
);

const LAND: Face = Face::EMPTY.types(Types::LAND);
const CAVE: Face = LAND.subtypes(Subtypes::of(&[Subtype::Cave]));
const WHITE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));

static FIELD: CardDef = card("Test Field", &[LAND.abilities(&[WHITE])]);
static WHITE_CAVE: CardDef = card("Test White Cave", &[CAVE.abilities(&[WHITE])]);

/// "{T}, Sacrifice this land: Add {C}{C}."
static COLLAPSING_CAVE: CardDef = card(
    "Test Collapsing Cave",
    &[CAVE.abilities(&[Ability::mana(
        Cost::of(mana("{0}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet {
            colors: 1 << 5,
            amount: 2,
        },
    )])],
);

/// "{T}: Add {C}. {1}, {T}: Add one mana of any color."
static FILTER_CAVE: CardDef = card(
    "Test Filter Cave",
    &[CAVE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])],
);

static ENCHANTMENTS_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ENCHANTMENT),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add {W}. Spend this mana only to cast an enchantment spell."
static SHRINE_CAVE: CardDef = card(
    "Test Shrine Cave",
    &[CAVE.abilities(&[WHITE.spent_only(&ENCHANTMENTS_ONLY)])],
);

/// "{T}, Sacrifice this land: Add {W}. Spend this mana only to cast an enchantment spell."
static CRUMBLING_SHRINE: CardDef = card(
    "Test Crumbling Shrine",
    &[CAVE.abilities(&[Ability::mana(
        Cost::of(mana("{0}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::White),
    )
    .spent_only(&ENCHANTMENTS_ONLY)])],
);

/// "{T}: Add {C}{C}."
static DEEP_CAVE: CardDef = card(
    "Test Deep Cave",
    &[CAVE.abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 1 << 5,
        amount: 2,
    })])],
);

/// {1}{W}: "When this enters, you gain 1 life for each mana from a Cave spent to cast it."
static SMALL_COUNTER: CardDef = card(
    "Test Small Counter",
    &[Face::EMPTY
        .cost(mana("{1}{W}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&GAIN)])],
);

/// 1/1: "This has flying as long as you have two or more unspent mana."
static HOARDER: CardDef = card(
    "Test Hoarder",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::UnspentMana(you()),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        })],
        ..Face::EMPTY
    }],
);

static ADDS_WHITE: ManaChange = ManaChange::Adds {
    tapped: Tapped::Your(Filter::Types(Types::LAND)),
    added: Added::Of(ManaSet::one(ManaColor::White)),
    produced: None,
};

/// "Whenever you tap a land for mana, add an additional {W}."
static FLARE: CardDef = card(
    "Test Flare",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_change(&ADDS_WHITE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &COUNTER,
    &COPIER,
    &PLAIN,
    &ANSWER,
    &FIELD,
    &WHITE_CAVE,
    &COLLAPSING_CAVE,
    &SHRINE_CAVE,
    &DEEP_CAVE,
    &SMALL_COUNTER,
]);

const DECK: &Decklist = &[
    (4, "Test Cave Counter"),
    (4, "Test Copier"),
    (4, "Test Plain Spell"),
    (4, "Test Answer"),
    (8, "Test Field"),
    (8, "Test White Cave"),
    (4, "Test Collapsing Cave"),
    (4, "Test Shrine Cave"),
    (4, "Test Deep Cave"),
    (4, "Test Small Counter"),
];

/// The same cards, and those whose mana abilities only the search for sequences plans.
static RICH: CardTable = CardTable::new(&[
    &COUNTER,
    &FIELD,
    &WHITE_CAVE,
    &FILTER_CAVE,
    &FLARE,
    &CRUMBLING_SHRINE,
    &HOARDER,
]);

const RICH_DECK: &Decklist = &[
    (8, "Test Cave Counter"),
    (8, "Test Field"),
    (8, "Test White Cave"),
    (8, "Test Filter Cave"),
    (8, "Test Flare"),
    (8, "Test Crumbling Shrine"),
    (4, "Test Hoarder"),
];

const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};

/// A game in which the starting player controls `lands`.
fn with(cards: &'static CardTable, deck: &Decklist, profile: Profile, lands: &[&str]) -> Game {
    let mut g = Game::with(cards, deck, profile);
    for land in lands {
        g.give(g.me, land, Zone::Battlefield);
    }
    g
}

/// Casts the card named `name` with the first payment offered, and returns how much life its
/// controller gains until nothing is left on the stack.
fn gained(g: &mut Game, name: &str) -> i64 {
    let before = g.s.player(g.me).life();
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    resolve_all(&g.t, &mut g.s, &mut g.x);
    i64::from(g.s.player(g.me).life() - before)
}

/// Taps the first untapped permanent named `name` for `color` at priority.
fn float(g: &mut Game, name: &str, color: ManaColor) {
    g.current();
    let slot = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.definition_name(&g.t, slot) == name && !g.s.object(slot).is_tapped())
        .expect("an untapped source");
    let permanent = g.s.permanent_at(slot).unwrap();
    crate::facade::mana::activate(&mut g.s, &g.t, &mut g.x.events, permanent, color).unwrap();
}

/// A payment taps the Caves first, whoever plans it: the player loses nothing by it.
#[test]
fn a_payment_for_a_spell_that_counts_it_spends_mana_from_a_cave_first() {
    let human = Profile {
        taps_mana: PlayerSet::EVERYONE,
        ..Profile::EXACT
    };
    for profile in [Profile::EXACT, GREEDY, human] {
        for (lands, expected) in [
            (&["Test Field"; 3][..], 0),
            (
                &["Test Field", "Test Field", "Test Field", "Test White Cave"],
                1,
            ),
            (
                &[
                    "Test Field",
                    "Test White Cave",
                    "Test Field",
                    "Test White Cave",
                    "Test Field",
                ],
                2,
            ),
            (&["Test White Cave"; 4], 3),
        ] {
            let mut g = with(&CARDS, DECK, profile, lands);
            assert_eq!(
                gained(&mut g, COUNTER.name),
                expected,
                "{profile:?} {lands:?}"
            );
        }
    }
}

/// Mana that a Cave made at priority counts as it floats, beside what the payment makes.
#[test]
fn floating_mana_from_a_cave_counts() {
    for profile in [Profile::EXACT, GREEDY] {
        let mut g = with(&CARDS, DECK, profile, &["Test Field"; 3]);
        g.give(g.me, WHITE_CAVE.name, Zone::Battlefield);
        float(&mut g, WHITE_CAVE.name, ManaColor::White);
        assert_eq!(g.s.player(g.me).marked_mana().len(), 1);
        assert_eq!(g.s.player(g.me).remembered_mana().len(), 0);
        assert_eq!(gained(&mut g, COUNTER.name), 1);
        assert!(g.s.player(g.me).marked_mana().is_empty());
    }
}

/// A spell that counts nothing takes the other mana of a kind, so the Cave's is left for one that
/// does, and the marks go with the mana.
#[test]
fn another_spell_leaves_the_mana_from_a_cave() {
    let mut g = with(
        &CARDS,
        DECK,
        Profile::EXACT,
        &["Test Field", "Test White Cave", "Test Field", "Test Field"],
    );
    float(&mut g, WHITE_CAVE.name, ManaColor::White);
    float(&mut g, FIELD.name, ManaColor::White);
    let plain = g.give(g.me, PLAIN.name, Zone::Hand);
    g.pick(cast(plain));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    assert_eq!(g.s.player(g.me).mana()[ManaColor::White], 1);
    assert_eq!(g.s.player(g.me).marked_mana()[0].chosen_type, 1);
    assert_eq!(gained(&mut g, COUNTER.name), 1);

    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test White Cave"]);
    float(&mut g, WHITE_CAVE.name, ManaColor::White);
    gained(&mut g, PLAIN.name);
    assert!(g.s.player(g.me).marked_mana().is_empty());
}

/// Marked mana that a step's end empties is gone, and mana that becomes another color instead of
/// being lost is still from the Cave.
#[test]
fn marked_mana_empties_and_changes_color_as_the_pool_does() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test White Cave"]);
    float(&mut g, WHITE_CAVE.name, ManaColor::White);
    let mut emptied = g.s;
    emptied.empty_mana_pools(Keeps::default());
    assert!(emptied.player(g.me).marked_mana().is_empty());

    // Kept mana that no Cave made says nothing of the Cave's.
    let mut kept = g.s;
    let until = vellum_card::Duration::EndOfTurn;
    kept.add_kept_mana(g.me, None, ManaColor::White, 1, until)
        .unwrap();
    kept.empty_mana_pools(Keeps {
        combat: false,
        turn: true,
    });
    assert_eq!(kept.player(g.me).mana()[ManaColor::White], 1);
    assert!(kept.player(g.me).marked_mana().is_empty());
    assert_eq!(kept.player(g.me).kept_mana().len(), 1);

    let becomes_black = PlayerRules::unspent_mana_becomes(ManaColor::Black).unspent_mana();
    g.s.empty_mana_pools_under(Keeps::default(), |_| becomes_black)
        .unwrap();
    let marked = g.s.player(g.me).marked_mana();
    assert_eq!(marked.len(), 1);
    assert_eq!(
        (marked[0].color, marked[0].chosen_type),
        (ManaColor::Black, 1)
    );
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Black], 1);
}

/// A Cave sacrificed for its mana was a Cave as it made it.
#[test]
fn a_cave_sacrificed_for_mana_counts() {
    for profile in [Profile::EXACT, GREEDY] {
        let lands = ["Test Collapsing Cave", "Test Field"];
        let mut g = with(&CARDS, DECK, profile, &lands);
        assert_eq!(gained(&mut g, COUNTER.name), 2, "{profile:?}");
    }
}

/// Mana whose spending is restricted remembers what made it as well.
#[test]
fn restricted_mana_from_a_cave_counts() {
    let lands = ["Test Field", "Test Field", "Test Field", "Test Shrine Cave"];
    let mut g = with(&CARDS, DECK, Profile::EXACT, &lands);
    assert_eq!(gained(&mut g, COUNTER.name), 1);

    let mut g = with(&CARDS, DECK, Profile::EXACT, &lands);
    float(&mut g, SHRINE_CAVE.name, ManaColor::White);
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 1);
    assert_eq!(gained(&mut g, COUNTER.name), 1);
}

/// The enters ability knows what was spent although its source has left the battlefield before
/// it resolves (see CR 608.2h).
#[test]
fn the_number_outlives_the_permanent() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test White Cave"; 3]);
    let before = g.s.player(g.me).life();
    let counter = g.give(g.me, COUNTER.name, Zone::Hand);
    let answer = g.give(g.me, ANSWER.name, Zone::Hand);
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(counter).zone(), Zone::Battlefield);
    g.pick(cast(answer));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(counter);
    }
    g.pass_both();
    assert_eq!(g.s.object(counter).zone(), Zone::Graveyard);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life() - before, 3);
}

/// A permanent that entered as a copy counts the mana spent to cast the card that became the
/// copy, and one that was not cast counts none.
#[test]
fn a_permanent_that_entered_as_a_copy_counts_its_own_mana() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test White Cave"; 3]);
    let counter = g.give(g.me, COUNTER.name, Zone::Battlefield);
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    let before = g.s.player(g.me).life();
    g.pick(cast(copier));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    g.pick(Opt::Object(counter));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life() - before, 3);
    assert_eq!(g.s.mana_spent_from(counter, 0), 0);
}

/// The search for sequences of activations, which a priced mana ability needs, spends as much
/// mana from Caves as it can, and mana another permanent adds is not the Cave's.
#[test]
fn sequences_prefer_caves_and_added_mana_is_not_theirs() {
    for profile in [Profile::EXACT, GREEDY] {
        let lands = ["Test Field", "Test Field", "Test Field", "Test Filter Cave"];
        let mut g = with(&RICH, RICH_DECK, profile, &lands);
        assert_eq!(gained(&mut g, COUNTER.name), 1, "{profile:?}");

        // The Field pays for the second Cave's {1}.
        let lands = ["Test Filter Cave", "Test Filter Cave", "Test White Cave"];
        let mut g = with(&RICH, RICH_DECK, profile, &lands);
        assert_eq!(gained(&mut g, COUNTER.name), 3, "{profile:?}");

        let lands = ["Test White Cave", "Test Field", "Test Flare"];
        let mut g = with(&RICH, RICH_DECK, profile, &lands);
        assert_eq!(gained(&mut g, COUNTER.name), 1, "{profile:?}");
    }
}

/// Restricted mana of a Cave sacrificed for it counts too, where a sequence is planned.
#[test]
fn restricted_mana_from_a_sacrificed_cave_counts() {
    let lands = ["Test Field", "Test Field", "Test Crumbling Shrine"];
    let mut g = with(&RICH, RICH_DECK, Profile::EXACT, &lands);
    assert_eq!(gained(&mut g, COUNTER.name), 1);
}

/// An ability that counts unspent mana changes as each mana is added, and the source of the next
/// is read all the same.
#[test]
fn an_ability_that_counts_unspent_mana_does_not_hide_the_source() {
    let lands = [
        "Test White Cave",
        "Test White Cave",
        "Test Filter Cave",
        "Test Hoarder",
    ];
    let mut g = with(&RICH, RICH_DECK, Profile::EXACT, &lands);
    float(&mut g, WHITE_CAVE.name, ManaColor::White);
    assert_eq!(gained(&mut g, COUNTER.name), 3);
}

/// Mana a Cave makes that the cost leaves floating is not spent, so a second Cave is worth
/// tapping beside one that makes two.
#[test]
fn mana_left_floating_does_not_count() {
    for profile in [Profile::EXACT, GREEDY] {
        let lands = ["Test Field", "Test Deep Cave", "Test White Cave"];
        let mut g = with(&CARDS, DECK, profile, &lands);
        assert_eq!(gained(&mut g, SMALL_COUNTER.name), 2, "{profile:?}");
    }
}

/// The marks and what a spell remembers of them mean the same in the wider layout.
#[test]
fn a_wide_game_counts_the_same() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test White Cave"; 3]);
    float(&mut g, WHITE_CAVE.name, ManaColor::White);
    let mut wide = g.s.widen();
    let marked = wide.player(g.me).marked_mana();
    assert_eq!((marked.len(), marked[0].marks), (1, 1));
    wide.add_mana(g.me, None, ManaColor::White, 1000).unwrap();
    let maker = wide.object_ref(wide.battlefield()[0]);
    wide.mark_mana(g.me, ManaColor::White, 1, 600, maker)
        .unwrap();
    let spent = wide.spend_marked_mana(g.me, ManaColor::White, 500, 1);
    assert_eq!(spent[0], 500);
    let spent = wide.spend_marked_mana(g.me, ManaColor::White, 450, 0);
    assert_eq!(spent[0], 50, "the unmarked mana went first");
}

/// Only the player's own sources and spell are read: an opponent's Cave is nothing to them.
#[test]
fn each_player_counts_their_own_mana() {
    let mut g = with(&CARDS, DECK, Profile::EXACT, &["Test Field"; 3]);
    g.give(g.them, WHITE_CAVE.name, Zone::Battlefield);
    assert_eq!(gained(&mut g, COUNTER.name), 0);
}

static TWO_COLORLESS: CardDef = card(
    "Test Two Colorless",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(
            ManaColor::Colorless,
            2,
        ))])],
);
/// "{T}: Add {W}{R}.", which only the sequencing solver can plan.
static WHITE_AND_RED: CardDef = card(
    "Test White And Red",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::TAP,
            &[
                vellum_card::Term::one(ManaColor::White),
                vellum_card::Term::one(ManaColor::Red),
            ],
        )])],
);
static THREE: CardDef = card(
    "Test Three Mana Spell",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

/// Four mana pays {2}{W}. The colorless mana pays the generic part, so the mana left
/// floating is red, which can pay more than {C} can.
#[test]
fn colorless_mana_pays_generic_before_spare_colored_mana() {
    static CARDS: CardTable = CardTable::new(&[&ISLAND, &TWO_COLORLESS, &WHITE_AND_RED, &THREE]);
    let deck = &[
        (37, ISLAND.name),
        (1, THREE.name),
        (1, TWO_COLORLESS.name),
        (1, WHITE_AND_RED.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    g.give(g.me, TWO_COLORLESS.name, Zone::Battlefield);
    g.give(g.me, WHITE_AND_RED.name, Zone::Battlefield);
    let spell = g.give(g.me, THREE.name, Zone::Hand);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 1);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Colorless], 0);
}
