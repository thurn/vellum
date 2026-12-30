//! Permissions to cast a card from outside the hand and what pays for the spell: life from the
//! top of a library (`Governed::CastFromLibraryTop` with `pay_life`), mana of any type
//! (`CastTerms::any_mana`), a permission that lasts until its source exiles another card
//! (`Duration::UntilAnotherExiledWithThis`), an additional cost from a graveyard
//! (`CastingOption::FromGraveyard`), mana for spells from one zone (`ManaRestriction::from`), the
//! cards that a permanent's escape cost exiled and those with a kind of counter in exile, with
//! test-only cards.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    dig_face_down, exile, exile_linked, exiled_with_this, may_cast_any_number_of_copies,
    may_cast_free, permit_cast, permit_play_free_for, sequence, those, top_of_library, you,
};
use vellum_card::prelude::{
    Ability, AlsoPays, CardDef, CastTerms, CastingKind, CastingOption, Castings, Condition, Cost,
    CostPart, CounterKind, Duration, Face, FaceIx, Filter, Governed, LayerSpec, ManaRestriction,
    Modification, Objects, Players, RuleChange, Term, Types, When, ZoneSet, card, card_with_shape,
    instant_or_sorcery, mana, with_counter,
};

use super::cast::{Game, index_of};
use super::{LAND, Other as _};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, PlayerSet, Profile};

/// "You may cast spells from the top of your library. If you cast a spell this way, pay life
/// equal to its mana value rather than pay its mana cost."
static LIFE: CardDef = card(
    "Test Life Rule",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: true,
            },
            when: When::AsUsual,
        })])],
);

/// "You may cast spells from the top of your library."
static MANA_RULE: CardDef = card(
    "Test Mana Rule",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })])],
);

/// A {2}{W} creature, "As an additional cost to cast this spell, pay 2 life."
static DEAR: CardDef = card(
    "Test Dear Creature",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .additional_cost(&[CostPart::Life(2)])],
);

/// A {1}{U}{C} creature, whose colorless symbol generic mana cannot pay either.
static COLORED: CardDef = card(
    "Test Colored Creature",
    &[Face::EMPTY
        .cost(mana("{1}{U}{C}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// "{0}: Exile the top card of your library. You may play that card until you exile another card
/// with this creature." and "{0}: Look at the top three cards of an opponent's library, exile
/// two of them face down, then put the rest on the bottom of their library in a random order.
/// You may play the exiled cards for as long as they remain exiled. Mana of any type can be
/// spent to cast spells this way."
static THIEF: CardDef = card(
    "Test Thief",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&sequence(&[
                exile_linked(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::UntilAnotherExiledWithThis,
                    CastTerms::PLAIN.played(),
                ),
            ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                dig_face_down(you(), &Players::EachOpponent, 3, 2),
                permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.played().any_mana(),
                ),
            ])),
        ])],
);

/// A {W} creature: "You may cast this card from your graveyard by discarding a card in addition
/// to paying its other costs."
static RETURNING: CardDef = card(
    "Test Returning Creature",
    &[Face::EMPTY
        .cost(mana("{W}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .casting(&[CastingOption::FromGraveyard {
            only_if: None,
            parts: &[CostPart::discard(Filter::Any)],
            enters_with: None,
        }])],
);

static FROM_EXILE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::EXILE,
    also: AlsoPays::Nothing,
    rider: None,
};

/// "{T}: Add three mana in any combination of types. Spend this mana only to cast spells from
/// exile."
static WATCH: CardDef = card(
    "Test Watch",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::mana_of(Cost::TAP, &[Term::each_of(0b11_1111, 3)]).spent_only(&FROM_EXILE)
        ])],
);

/// "{0}: Exile the top card of your library. You may cast instant and sorcery spells from among
/// them this turn without paying their mana costs."
static STUDENT: CardDef = card(
    "Test Student",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.free().spells(&instant_or_sorcery()),
            ),
        ]))])],
);

/// A creature with the instant Test Errand as its Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Errant",
    Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{2}{W}"))
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .for_shape(Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Errand")
            .cost(mana("{W}"))
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

/// "{0}: Exile the top card of your library. You may play that card this turn. You may cast
/// artifact spells this way without paying their mana costs."
static ARMORER: CardDef = card(
    "Test Armorer",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_play_free_for(
                you(),
                those(),
                Duration::EndOfTurn,
                &CastTerms::PLAIN.played(),
                &Filter::Types(Types::ARTIFACT),
            ),
        ]))])],
);

/// A {X}{1} artifact.
static X_ARTIFACT: CardDef = card(
    "Test X Artifact",
    &[Face::EMPTY.cost(mana("{X}{1}")).types(Types::ARTIFACT)],
);

/// Only the front of this modal card grants permission from exile. Both faces cost {0}.
static EXILED: CardDef = card_with_shape(
    "Test Exiled Front",
    Shape::Modal,
    &[
        Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::ARTIFACT)
            .casting(&[CastingOption::FromExile])
            .for_shape(Shape::Modal, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Exiled Back")
            .cost(mana("{0}"))
            .types(Types::ARTIFACT)
            .for_shape(Shape::Modal, FaceIx::BACK),
    ],
);

/// "{0}: Exile the top two cards of your library. You may play one of those cards this turn."
static ONE_OF_TWO: CardDef = card(
    "Test One Of Two",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().once(),
            ),
        ]))])],
);

/// "{0}: Each opponent exiles the top two cards of their library. You may cast spells from among
/// those cards this turn. If you cast a spell this way, pay life equal to that spell's mana value
/// rather than pay its mana cost."
static PACT: CardDef = card(
    "Test Pact",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.pay_life_mana_value().worded_this_turn(),
            ),
        ]))])],
);

/// "Escape—{0}, Exile two other cards from your graveyard. This creature escapes with "{0}: You may
/// cast a spell from among cards exiled with this creature without paying its mana cost.""
static ESCAPED: CardDef = card(
    "Test Escaped",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[
            Ability::escape(),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Paid(CastingKind::Escape)),
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&[Ability::activated(Cost::NONE).effect(&may_cast_free(you(), exiled_with_this()))])
        .casting(&[CastingOption::Escape {
            cost: mana("{0}"),
            parts: &[CostPart::exile_other(2, Zone::Graveyard, Filter::Any)],
        }])],
);

/// "{0}: Copy each exiled card you own with a kick counter on it. You may cast the copies."
static KICKER: CardDef = card(
    "Test Kicker",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&may_cast_any_number_of_copies(
                you(),
                Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::All(&[
                        Filter::Owned(&Players::You),
                        with_counter(CounterKind::Kick),
                    ]),
                },
                &CastTerms::PLAIN,
            )),
        ])],
);

/// An artifact for {0}.
static TRINKET: CardDef = card(
    "Test Trinket",
    &[Face::EMPTY.cost(mana("{0}")).types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[
    &PACT,
    &ESCAPED,
    &KICKER,
    &TRINKET,
    &ONE_OF_TWO,
    &EXILED,
    &ARMORER,
    &X_ARTIFACT,
    &LAND,
    &LIFE,
    &MANA_RULE,
    &DEAR,
    &COLORED,
    &THIEF,
    &RETURNING,
    &WATCH,
    &STUDENT,
    &ERRANT,
]);

const DECK: &Decklist = &[
    (4, ARMORER.name),
    (4, X_ARTIFACT.name),
    (2, EXILED.name),
    (2, ONE_OF_TWO.name),
    (1, PACT.name),
    (1, ESCAPED.name),
    (1, KICKER.name),
    (6, TRINKET.name),
    (17, "Test Land"),
    (2, "Test Life Rule"),
    (2, "Test Mana Rule"),
    (4, "Test Dear Creature"),
    (6, "Test Colored Creature"),
    (2, "Test Thief"),
    (4, "Test Returning Creature"),
    (2, "Test Watch"),
    (2, "Test Student"),
    (4, "Test Errant"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn cast_back(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::BACK,
        costs,
    }
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

/// Puts the permanent in `slot` into its owner's graveyard, as its death does.
fn dies(g: &mut Game, slot: Slot) {
    g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
        .unwrap();
}

/// Activates the ability at `index` of `source` and resolves it.
fn activate(g: &mut Game, source: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot: source,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(index)),
    });
    g.pass_both();
}

#[test]
fn a_spell_from_the_library_costs_its_mana_value_in_life_beside_its_other_costs() {
    let mut g = game();
    let me = g.me;
    g.give(me, LIFE.name, Zone::Battlefield);
    let dear = g.on_top(me, DEAR.name);
    assert!(!offered(&mut g, cast_with(dear, Castings::NONE)));
    g.pick(cast_with(dear, Castings::FREE));
    assert_eq!(g.s.player(me).life(), 15, "three for its mana, and two");
    g.pass_both();
    assert_eq!(g.s.object(dear).zone(), Zone::Battlefield);
}

#[test]
fn a_player_without_the_life_is_not_offered_the_spell() {
    for (life, castable) in [(4, false), (5, true)] {
        let mut g = game();
        let me = g.me;
        g.give(me, LIFE.name, Zone::Battlefield);
        let dear = g.on_top(me, DEAR.name);
        g.s.board().set_life(me, life);
        assert_eq!(
            offered(&mut g, cast_with(dear, Castings::FREE)),
            castable,
            "{life} life"
        );
    }
}

#[test]
fn another_permission_lets_the_mana_cost_be_paid_instead() {
    let mut g = game();
    let me = g.me;
    g.give(me, LIFE.name, Zone::Battlefield);
    g.give(me, MANA_RULE.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let dear = g.on_top(me, DEAR.name);
    assert!(offered(&mut g, cast_with(dear, Castings::FREE)));
    g.pick(cast_with(dear, Castings::NONE));
    assert_eq!(g.s.player(me).life(), 18, "only the additional cost");
}

#[test]
fn the_next_card_exiled_ends_the_permission_for_the_last() {
    let mut g = game();
    let me = g.me;
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let first = g.on_top(me, LAND.name);
    activate(&mut g, thief, 0);
    assert!(offered(&mut g, Opt::PlayLand(first)));
    let second = g.on_top(me, LAND.name);
    activate(&mut g, thief, 0);
    assert!(!offered(&mut g, Opt::PlayLand(first)));
    assert!(offered(&mut g, Opt::PlayLand(second)));
}

#[test]
fn another_creature_s_exile_ends_nothing_and_a_dead_one_s_still_does() {
    let mut g = game();
    let me = g.me;
    let thieves = [
        g.give(me, THIEF.name, Zone::Battlefield),
        g.give(me, THIEF.name, Zone::Battlefield),
    ];
    let first = g.on_top(me, LAND.name);
    activate(&mut g, thieves[0], 0);
    let second = g.on_top(me, LAND.name);
    activate(&mut g, thieves[1], 0);
    assert!(offered(&mut g, Opt::PlayLand(first)));
    assert!(offered(&mut g, Opt::PlayLand(second)));

    // The first dies with its ability on the stack: the card is still exiled with it.
    let third = g.on_top(me, LAND.name);
    g.pick(Opt::Activate {
        slot: thieves[0],
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    dies(&mut g, thieves[0]);
    g.pass_both();
    assert_eq!(g.s.object(thieves[0]).zone(), Zone::Graveyard);
    assert!(!offered(&mut g, Opt::PlayLand(first)));
    assert!(offered(&mut g, Opt::PlayLand(second)));
    assert!(offered(&mut g, Opt::PlayLand(third)));
}

#[test]
fn stolen_cards_are_known_to_the_thief_alone_and_paid_with_any_mana() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let land = g.on_top(them, LAND.name);
    let creature = g.on_top(them, COLORED.name);
    // A player who knew a card before it was exiled still knows it, so its owner must not know
    // the cards the test put on top of their library.
    for card in [creature, land] {
        g.s.board().set_known(them, card, false);
    }
    activate(&mut g, thief, 1);
    g.pick_object(creature);
    g.pick_object(land);
    for card in [creature, land] {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
        assert!(g.s.knows(me, card));
        assert!(!g.s.knows(them, card));
    }
    // {1}{U}{C} from three lands that make one color.
    g.pick(cast_with(creature, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(creature), me);
    assert!(offered(&mut g, Opt::PlayLand(land)));
}

/// The limit is about the spell and not the card: of a creature card with an Adventure, the
/// Adventure may be cast and the creature may not, and a creature card gives nothing to cast.
#[test]
fn a_permission_for_instants_and_sorceries_reads_the_face_that_is_cast() {
    let mut g = game();
    let me = g.me;
    let student = g.give(me, STUDENT.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let errant = g.on_top(me, ERRANT.name);
    activate(&mut g, student, 0);
    let creature = g.on_top(me, DEAR.name);
    activate(&mut g, student, 0);
    for costs in [Castings::NONE, Castings::FREE] {
        assert!(!offered(&mut g, cast_with(errant, costs)));
        assert!(!offered(&mut g, cast_with(creature, costs)));
    }
    g.pick(cast_back(errant, Castings::NONE));
    assert_eq!(g.s.object(errant).zone(), Zone::Stack);
    let untapped = |g: &Game| {
        (g.s.battlefield().iter())
            .filter(|&&slot| !g.s.object(slot).is_tapped())
            .count()
    };
    assert_eq!(untapped(&g), 4, "it was free");
    // Resolving the Adventure lets the creature be cast, for its cost.
    g.pass_both();
    assert!(offered(&mut g, cast_with(errant, Castings::NONE)));
    assert!(!offered(&mut g, cast_back(errant, Castings::NONE)));
}

#[test]
fn a_card_cast_from_the_graveyard_costs_a_discard_and_is_not_exiled() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    let returning = g.give(me, RETURNING.name, Zone::Graveyard);
    let discarded = g.give(me, THIEF.name, Zone::Hand);
    let way = cast_with(returning, Castings::only(0));
    assert!(!offered(&mut g, cast_with(returning, Castings::NONE)));
    g.pick(way);
    if !g.s.stack().is_empty() && g.s.object(discarded).zone() == Zone::Hand {
        g.pick_object(discarded);
    }
    g.pass_both();
    assert_eq!(g.s.object(discarded).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(returning).zone(), Zone::Battlefield);
    dies(&mut g, returning);
    assert_eq!(g.s.object(returning).zone(), Zone::Graveyard);
}

#[test]
fn mana_for_spells_from_exile_pays_for_no_spell_from_the_hand() {
    let mut g = game();
    let me = g.me;
    g.give(me, WATCH.name, Zone::Battlefield);
    let thief = g.give(me, THIEF.name, Zone::Battlefield);
    let held = g.give(me, COLORED.name, Zone::Hand);
    assert!(!offered(&mut g, cast_with(held, Castings::NONE)));
    let exiled = g.on_top(me, COLORED.name);
    activate(&mut g, thief, 0);
    assert!(!offered(&mut g, cast_with(held, Castings::NONE)));
    g.pick(cast_with(exiled, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(exiled).zone(), Zone::Battlefield);
}

/// "You may cast artifact spells this way without paying their mana costs" adds a way to cast an
/// artifact spell, beside paying its mana cost, and none to cast another spell. A land is played.
#[test]
fn a_permission_with_some_spells_free_offers_both_ways_to_cast_them() {
    let mut g = game();
    let me = g.me;
    let armorer = g.give(me, ARMORER.name, Zone::Battlefield);
    let artifact = g.on_top(me, X_ARTIFACT.name);
    activate(&mut g, armorer, 0);
    let creature = g.on_top(me, COLORED.name);
    activate(&mut g, armorer, 0);
    let land = g.on_top(me, LAND.name);
    activate(&mut g, armorer, 0);
    assert!(offered(&mut g, cast_with(artifact, Castings::FREE)));
    assert!(!offered(&mut g, cast_with(artifact, Castings::NONE)));
    assert!(!offered(&mut g, cast_with(creature, Castings::FREE)));
    assert!(offered(&mut g, Opt::PlayLand(land)));

    g.give(me, LAND.name, Zone::Battlefield);
    assert!(offered(&mut g, cast_with(artifact, Castings::NONE)));
    g.pick(cast_with(artifact, Castings::FREE));
    g.pass_both();
    assert_eq!(g.s.object(artifact).zone(), Zone::Battlefield);
}

/// An artifact in hand is not cast "this way", and neither is one the opponent's ability exiled.
#[test]
fn only_the_permitted_player_casts_the_permitted_card_free() {
    let mut g = game();
    let me = g.me;
    let armorer = g.give(me, ARMORER.name, Zone::Battlefield);
    let in_hand = g.give(me, X_ARTIFACT.name, Zone::Hand);
    let theirs = g.give(me.other(), X_ARTIFACT.name, Zone::Exile);
    let exiled = g.on_top(me, X_ARTIFACT.name);
    activate(&mut g, armorer, 0);
    assert!(offered(&mut g, cast_with(exiled, Castings::FREE)));
    assert!(!offered(&mut g, cast_with(in_hand, Castings::FREE)));
    assert!(!offered(&mut g, cast_with(theirs, Castings::FREE)));
}

#[test]
fn only_the_face_with_the_permission_can_be_cast_from_face_up_exile() {
    let mut g = game();
    let slot = g.give(g.me, EXILED.name, Zone::Exile);
    let hidden = g.give(g.me, EXILED.name, Zone::Exile);
    g.s.turn_face_down_in_exile(hidden, PlayerSet::NOBODY, false);
    assert!(!g.offers_cast(hidden));
    assert!(!offered(&mut g, cast_back(slot, Castings::NONE)));
    assert!(!offered(&mut g, cast_with(slot, Castings::only(0))));
    assert!(!offered(&mut g, cast_with(slot, Castings::FREE)));
    g.pick(cast_with(slot, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
}

/// A spell cast by its own permission is not the one card that another effect lets its
/// controller play, as when Unlucky Witness exiles Squee, the Immortal and a land. The player
/// chooses the permission (see CR 601.3). `XMage` asks for that choice, which its script can't
/// answer, and Forge ends the other effect however the card is cast, so no oracle plays this.
#[test]
fn a_card_with_its_own_permission_leaves_the_one_play_of_another_effect() {
    let mut g = game();
    let me = g.me;
    let source = g.give(me, ONE_OF_TWO.name, Zone::Battlefield);
    let land = g.on_top(me, LAND.name);
    let own = g.on_top(me, EXILED.name);
    activate(&mut g, source, 0);
    assert_eq!(g.s.object(own).zone(), Zone::Exile);
    g.pick(cast_with(own, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(own).zone(), Zone::Battlefield);
    assert!(offered(&mut g, Opt::PlayLand(land)));
}

/// A permission is about each card on its own ([CR 400.7]): "An object that moves from one zone to
/// another becomes a new object with no memory of, or relation to, its previous existence." So
/// casting one card leaves the other permitted, and a card that has left exile and come back is not.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[test]
fn each_card_exiled_together_is_cast_for_its_own_life() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pact = g.give(me, PACT.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let dear = g.on_top(them, DEAR.name);
    let trinket = g.on_top(them, TRINKET.name);
    activate(&mut g, pact, 0);
    // The life is the only cost that replaces the mana cost, though the lands could pay it.
    assert!(!offered(&mut g, cast_with(dear, Castings::NONE)));
    g.pick(cast_with(dear, Castings::FREE));
    assert_eq!(g.s.player(me).life(), 15, "three for its mana, and two");
    // A creature spell on the stack leaves no time for an artifact.
    assert!(!offered(&mut g, cast_with(trinket, Castings::FREE)));
    g.pass_both();
    assert_eq!(g.s.controller(dear), me);
    assert!(offered(&mut g, cast_with(trinket, Castings::FREE)));

    dies(&mut g, trinket);
    g.s.move_object(&mut Sink::off(), trinket, Zone::Exile, Place::Top)
        .unwrap();
    assert!(!offered(&mut g, cast_with(trinket, Castings::FREE)));
}

/// "The ability Skyway Robber escapes with only allows you to cast cards exiled with its escape
/// ability the last time it escaped."
#[test]
fn a_creature_casts_only_what_its_last_escape_exiled() {
    let mut g = game();
    let me = g.me;
    let escaped = g.give(me, ESCAPED.name, Zone::Graveyard);
    let ability = Opt::Activate {
        slot: escaped,
        ability: vellum_card::ObjectAbility::Granted(0),
    };
    let first: Vec<Slot> = (0..2)
        .map(|_| g.give(me, TRINKET.name, Zone::Graveyard))
        .collect();
    g.pick(cast_with(escaped, Castings::only(0)));
    g.pass_both();
    assert!(offered(&mut g, ability));

    dies(&mut g, escaped);
    let second: Vec<Slot> = (0..2)
        .map(|_| g.give(me, TRINKET.name, Zone::Graveyard))
        .collect();
    g.pick(cast_with(escaped, Castings::only(0)));
    g.pass_both();
    // One of the two cards leaves exile before the ability resolves.
    dies(&mut g, second[0]);
    g.pick(ability);
    g.pass_both();
    for (slot, castable) in [
        (first[0], false),
        (first[1], false),
        (second[0], false),
        (second[1], true),
    ] {
        assert_eq!(offered(&mut g, cast_with(slot, Castings::NONE)), castable);
    }
}

#[test]
fn a_creature_that_did_not_escape_has_no_such_ability() {
    let mut g = game();
    let me = g.me;
    let creature = g.give(me, ESCAPED.name, Zone::Hand);
    g.pick(cast_with(creature, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
    let ability = vellum_card::ObjectAbility::Granted(0);
    assert!(!offered(
        &mut g,
        Opt::Activate {
            slot: creature,
            ability
        }
    ));
}

/// The cards are found by their owner and their counters, whichever permanent exiled them.
#[test]
fn copies_are_offered_of_every_card_you_own_with_the_counter() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let kicker = g.give(me, KICKER.name, Zone::Battlefield);
    let mine = [
        g.give(me, TRINKET.name, Zone::Exile),
        g.give(me, TRINKET.name, Zone::Exile),
    ];
    let unmarked = g.give(me, TRINKET.name, Zone::Exile);
    let theirs = g.give(them, TRINKET.name, Zone::Exile);
    for slot in [mine[0], mine[1], theirs] {
        let card = g.s.current(g.s.object_ref(slot)).unwrap();
        let _added = (g.s)
            .add_counters(card, CounterKind::Kick, 1, false)
            .unwrap();
    }
    activate(&mut g, kicker, 0);
    // Two cards that are alike are offered as one of them.
    for slot in [unmarked, theirs] {
        assert!(!offered(&mut g, cast_with(slot, Castings::NONE)));
    }
    g.pick(cast_with(mine[0], Castings::NONE));
    assert!(!offered(&mut g, cast_with(mine[0], Castings::NONE)));
    assert!(offered(&mut g, cast_with(mine[1], Castings::NONE)));
    g.pick(Opt::Pass);
    assert_eq!(
        g.s.object(mine[0]).zone(),
        Zone::Exile,
        "only a copy was cast"
    );
}
