//! What cards do with face-down permanents besides turning them up for a cost: a player looks at
//! their opponents' ([`PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`]), an effect turns one face up
//! ([`vellum_card::Effect::TurnFaceUp`]) or down ([`vellum_card::Effect::TurnFaceDown`]), an Aura keeps one face down
//! ([`Governed::TurnFaceUp`]), and the turn remembers who played one
//! (`Condition::FaceDownPlay`). Tested through decisions with test-only cards.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{destroy, modify, permanents, sequence};
use vellum_card::phrases::ATTACHED_CANT_BE_TURNED_FACE_UP;
use vellum_card::prelude::{
    Ability, CardDef, CastingOption, Condition, Cost, Duration, Effect, Face, FaceDownEffect,
    Filter, Governed, KeywordEffect, LayerSpec, ManaCost, Modification, Objects, PlayerRules,
    Players, RuleChange, Subtype, Subtypes, TargetSpec, Trigger, Types, When, card, change_rule,
    gain_life, if_then, target, top_of_library, turn_face_down, turn_face_up, you,
};
use vellum_card::{Subject, TriggerEvent, TurnStep, card_with_shape};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile, turn};

/// "You may look at face-down creatures your opponents control any time."
static CAMERA: CardDef = card(
    "Test Camera",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
            when: When::AsUsual,
        })])],
);

/// "Enchanted permanent is a land."
static BURIAL: CardDef = card(
    "Test Burial",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::SetTypes(Types::LAND)],
            }),
        ])],
);

/// A 3/3 for {0} mana and a morph cost of {0}, with "When this creature is turned face up, you
/// gain 1 life."
static MORPH: CardDef = card(
    "Test Free Morph",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&gain_life(you(), 1))],
        casting: &[CastingOption::Morph(Cost::mana(ManaCost::NONE))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Turn target permanent face up." It targets any permanent, so that a face-up one can be
/// named too.
static LIGHT: CardDef = card(
    "Test Light",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&turn_face_up(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Turn target permanent face down."
static DUSK: CardDef = card(
    "Test Dusk",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&turn_face_down(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 for {1} without morph, which its controller could turn up for {1} if it were manifested.
static PLAIN: CardDef = card(
    "Test Plain Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::new(1, [0; 6]),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A double-faced 1/1.
static TWO_FACED: CardDef = card_with_shape(
    "Test Two-Faced",
    Shape::Transforming,
    &[
        Face {
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(1),
            has_mana_cost: true,
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::FRONT),
        Face {
            name: "Test Second Face",
            types: Types::CREATURE,
            power: Some(5),
            toughness: Some(5),
            ..Face::EMPTY
        }
        .for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

/// "If a permanent entered the battlefield face down under your control this turn or you turned
/// a permanent face up this turn, you gain 100 life."
static ASKER: CardDef = card(
    "Test Face-Down Asker",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&if_then(
            Condition::FaceDownPlay(Players::You),
            &gain_life(you(), 100),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Until end of turn, you may look at face-down creatures your opponents control any time."
static GLANCE: CardDef = card(
    "Test Glance",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Exile each creature you control with disguise in a face-down pile, shuffle that pile, then
/// cloak them."
static PILE: CardDef = card(
    "Test Pile",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::CloakShuffled(Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: Filter::All(&[Filter::Whose(&Players::You), Filter::HasDisguise]),
                }),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Exile each creature you control with disguise and the top two cards of your library in a
/// face-down pile, shuffle that pile, then cloak those cards. They enter tapped."
static TAPPED_PILE: CardDef = card(
    "Test Tapped Pile",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::CloakShuffledTapped(Objects::And(&DISGUISED_PERMANENTS, &TOP_TWO)),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Exile each creature you control with disguise in a face-down pile, shuffle that pile, then
/// manifest those cards."
static MANIFEST_PILE: CardDef = card(
    "Test Manifest Pile",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ManifestShuffled(DISGUISED_PERMANENTS_PILE),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const DISGUISED_PERMANENTS_PILE: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: Filter::All(&[Filter::Whose(&Players::You), Filter::HasDisguise]),
};

static DISGUISED_PERMANENTS: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: Filter::All(&[Filter::Whose(&Players::You), Filter::HasDisguise]),
};

static TOP_TWO: Objects = top_of_library(&Players::You, 2);

/// "Return each creature card in your graveyard to the battlefield face down under its owner's
/// control."
static RETURN: CardDef = card(
    "Test Return",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ReturnFaceDown(Objects::InZoneOf {
                    zone: vellum_card::Zone::Graveyard,
                    players: &Players::You,
                    filter: Filter::Types(Types::CREATURE),
                }),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever a face-down creature you control dies, you gain 1 life.", on a creature.
static MOURNER: CardDef = card(
    "Test Mourner",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::FaceDown,
            ])),
        ))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Destroy all creatures."
static SWEEP: CardDef = card(
    "Test Sweep",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&destroy(Objects::All {
            zone: vellum_card::Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Two creatures with disguise {0}.
static HIDDEN: CardDef = card("Test Hidden Creature", &[DISGUISED]);
static MASKED: CardDef = card("Test Masked Creature", &[DISGUISED]);
const DISGUISED: Face = Face {
    types: Types::CREATURE,
    power: Some(4),
    toughness: Some(4),
    casting: &[CastingOption::Disguise(Cost::mana(ManaCost::NONE))],
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "Permanents your opponents control can't be turned face up during your turn."
static GUARD: CardDef = card(
    "Test Guard",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TurnFaceUp(Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::Whose(&Players::EachOpponent),
            }),
            when: When::Never,
        })
        .only_if(&Condition::TurnOf(Players::You))])],
);

/// "Enchanted permanent can't be turned face up", as Unable to Scream says it.
static LID: CardDef = card(
    "Test Lid",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::rule_change(&ATTACHED_CANT_BE_TURNED_FACE_UP),
        ])],
);

/// "Exile the top card of your library face down. Turn it face up. Creatures gain flying until end
/// of turn."
static UNCOVER: CardDef = card(
    "Test Uncover",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                top_of_library(&Players::You, 1),
            ))),
            turn_face_up(Objects::Those),
            modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::AddKeywords(vellum_card::Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &GLANCE,
    &MOURNER,
    &SWEEP,
    &RETURN,
    &PILE,
    &HIDDEN,
    &MASKED,
    &GUARD,
    &LAND,
    &CAMERA,
    &BURIAL,
    &MORPH,
    &LIGHT,
    &ASKER,
    &LID,
    &DUSK,
    &PLAIN,
    &TWO_FACED,
    &TAPPED_PILE,
    &UNCOVER,
    &MANIFEST_PILE,
]);

fn game() -> Game {
    let deck = &[
        (12, LAND.name),
        (1, CAMERA.name),
        (1, BURIAL.name),
        (2, MORPH.name),
        (3, LIGHT.name),
        (2, ASKER.name),
        (1, LID.name),
        (3, DUSK.name),
        (1, PLAIN.name),
        (1, TWO_FACED.name),
        (2, GLANCE.name),
        (1, PILE.name),
        (1, TAPPED_PILE.name),
        (1, MANIFEST_PILE.name),
        (1, MOURNER.name),
        (1, SWEEP.name),
        (1, RETURN.name),
        (1, HIDDEN.name),
        (1, MASKED.name),
        (1, GUARD.name),
        (1, UNCOVER.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

/// The card `name` on `player`'s battlefield face down, known to no opponent, as a morph spell
/// that resolved leaves it.
fn face_down(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Morphed).unwrap();
    let other = if player == g.me { g.them } else { g.me };
    g.s.forget(other, slot);
    slot
}

/// Casts `spell` from `player`'s hand, aimed at `at` if it has a target, and resolves it and
/// what it triggers.
fn play(g: &mut Game, player: Seat, spell: &str, at: Option<Slot>) {
    let slot = g.give(player, spell, Zone::Hand);
    g.main(player);
    g.pick(cast(slot));
    if let Some(at) = at
        && g.current().kind == DecisionKind::Target
    {
        // Face-down targets are listed as options, in the order they entered.
        let d = g.current();
        if index_of(&d, Opt::Object(at)).is_some() {
            g.pick(Opt::Object(at));
        } else {
            g.pick_object(at);
        }
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

fn is_down(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).face().is_face_down()
}

/// The permission shows its player the opponent's face-down creature, and shows the opponent
/// nothing. What was seen stays known after the permission has gone ([CR 708.5] lets nobody
/// unsee a card), and one that enters later is not seen.
///
/// [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
#[test]
fn a_player_looks_at_opponents_face_down_creatures_while_the_permission_lasts() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = face_down(&mut g, them, MORPH.name);
    g.decide();
    assert!(!g.s.knows(me, theirs), "no permission yet");
    let camera = g.give(me, CAMERA.name, Zone::Battlefield);
    let mine = face_down(&mut g, me, MORPH.name);
    g.decide();
    assert!(g.s.knows(me, theirs));
    assert!(!g.s.knows(them, mine), "the opponent has no permission");
    g.s.board().place(camera, Zone::Graveyard).unwrap();
    let later = face_down(&mut g, them, LIGHT.name);
    g.decide();
    assert!(g.s.knows(me, theirs), "already seen");
    assert!(!g.s.knows(me, later));
}

#[test]
fn a_face_down_permanent_that_is_no_creature_is_not_looked_at() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let burial = g.give(me, BURIAL.name, Zone::Battlefield);
    let land = face_down(&mut g, them, MORPH.name);
    g.s.board().attach(burial, land);
    g.give(me, CAMERA.name, Zone::Battlefield);
    g.decide();
    assert!(!g.s.knows(me, land));
}

#[test]
fn a_face_down_spell_is_not_looked_at_until_it_is_a_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, CAMERA.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(them, LAND.name, Zone::Battlefield);
    }
    let card = g.give(them, MORPH.name, Zone::Hand);
    g.main(them);
    g.pick(Opt::cast(card, FaceIx::DOWN, Castings::NONE));
    // The spell on the stack is asked about at a real decision: whether to respond to it.
    g.give(me, ASKER.name, Zone::Hand);
    g.decide();
    assert_eq!(g.s.object(card).zone(), Zone::Stack);
    assert!(!g.s.knows(me, card), "a spell");
    g.pick(Opt::Pass);
    g.decide();
    assert_eq!(g.s.object(card).zone(), Zone::Battlefield);
    assert!(g.s.knows(me, card), "a creature");
}

/// An effect turns up any player's face-down permanent, which triggers on that, and leaves a
/// face-up one alone.
#[test]
fn an_effect_turns_an_opponents_permanent_face_up() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = face_down(&mut g, them, MORPH.name);
    let life = g.s.player(them).life();
    play(&mut g, me, LIGHT.name, Some(theirs));
    assert!(!is_down(&g, theirs));
    assert_eq!(g.s.player(them).life(), life + 1, "its trigger");
    play(&mut g, me, LIGHT.name, Some(theirs));
    assert_eq!(g.s.player(them).life(), life + 1, "it was face up already");
}

/// See [CR 701.40g]: "its controller reveals it and leaves it face down."
///
/// [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
#[test]
fn an_instant_card_is_revealed_and_stays_face_down() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let instant = face_down(&mut g, me, ASKER.name);
    play(&mut g, me, LIGHT.name, Some(instant));
    assert!(is_down(&g, instant));
    assert!(g.s.knows(them, instant));
}

/// Neither the special action nor an effect turns up what the Aura is on, and both do again once
/// the Aura has left.
#[test]
fn an_aura_keeps_a_permanent_face_down() {
    let mut g = game();
    let me = g.me;
    let mine = face_down(&mut g, me, MORPH.name);
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(mine)).is_some(), "{d:?}");
    let lid = g.give(me, LID.name, Zone::Battlefield);
    g.s.board().attach(lid, mine);
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(mine)).is_none(), "{d:?}");
    play(&mut g, me, LIGHT.name, Some(mine));
    assert!(is_down(&g, mine));
    g.s.board().place(lid, Zone::Graveyard).unwrap();
    g.pick(Opt::TurnFaceUp(mine));
    assert!(!is_down(&g, mine));
}

/// The player who turned a permanent up did so, whoever controls it, and it is forgotten when the
/// turn ends.
#[test]
fn the_turn_remembers_who_turned_a_permanent_face_up() {
    let gained = |player: fn(&Game) -> Seat| {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let theirs = face_down(&mut g, them, MORPH.name);
        play(&mut g, me, LIGHT.name, Some(theirs));
        let asks = player(&g);
        let slot = g.give(asks, ASKER.name, Zone::Hand);
        let before = g.s.player(asks).life();
        if asks == them {
            g.pick(Opt::Pass);
        }
        g.pick(cast(slot));
        while !g.s.stack().is_empty() {
            g.pass_both();
        }
        g.s.player(asks).life() - before
    };
    assert_eq!(gained(|g| g.me), 100);
    assert_eq!(gained(|g| g.them), 0, "they turned nothing up");
}

/// A creature turned face down is a 2/2 that every player still knows, and its morph cost turns
/// it up again.
#[test]
fn an_effect_turns_a_creature_face_down_and_its_morph_cost_turns_it_up() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, MORPH.name, Zone::Battlefield);
    play(&mut g, me, DUSK.name, Some(mine));
    assert!(is_down(&g, mine));
    assert_eq!((g.s.power(&g.t, mine), g.s.toughness(&g.t, mine)), (2, 2));
    assert!(g.s.knows(them, mine), "it was seen face up");
    g.pick(Opt::TurnFaceUp(mine));
    assert!(!is_down(&g, mine));
    assert_eq!((g.s.power(&g.t, mine), g.s.toughness(&g.t, mine)), (3, 3));
}

/// Only a manifested permanent is turned up for its mana cost (see [CR 701.40b]), and it is
/// manifested only "for as long as it remains face down" ([CR 701.40a]).
///
/// [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a
/// [CR 701.40b]: https://yawgatog.com/resources/magic-rules/#R70140b
#[test]
fn a_creature_turned_face_down_is_not_turned_up_for_its_mana_cost() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    let mine = g.give(me, PLAIN.name, Zone::Battlefield);
    g.s.board().set_face(mine, FaceIx::DOWN);
    g.s.board().remember(mine, Memo::Manifested).unwrap();
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(mine)).is_some(), "{d:?}");
    play(&mut g, me, LIGHT.name, Some(mine));
    assert!(!is_down(&g, mine));
    play(&mut g, me, DUSK.name, Some(mine));
    assert!(is_down(&g, mine));
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(mine)).is_none(), "{d:?}");
}

/// Nothing happens to a face-down permanent, which stays manifested (see [CR 708.2b]), or to a
/// double-faced one (see [CR 712.13]).
///
/// [CR 708.2b]: https://yawgatog.com/resources/magic-rules/#R7082b
/// [CR 712.13]: https://yawgatog.com/resources/magic-rules/#R71213
#[test]
fn a_face_down_or_double_faced_permanent_is_not_turned_face_down() {
    let mut g = game();
    let me = g.me;
    let manifested = g.give(me, PLAIN.name, Zone::Battlefield);
    g.s.board().set_face(manifested, FaceIx::DOWN);
    g.s.board().remember(manifested, Memo::Manifested).unwrap();
    play(&mut g, me, DUSK.name, Some(manifested));
    assert!(is_down(&g, manifested) && g.s.manifested(manifested));
    let two_faced = g.give(me, TWO_FACED.name, Zone::Battlefield);
    play(&mut g, me, DUSK.name, Some(two_faced));
    assert!(!is_down(&g, two_faced));
    assert_eq!(
        (g.s.power(&g.t, two_faced), g.s.toughness(&g.t, two_faced)),
        (1, 1)
    );
}

/// A look that a resolved ability allows lasts for its turn, and what was seen stays known.
#[test]
fn a_player_looks_at_face_down_creatures_until_the_turn_ends() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = face_down(&mut g, them, MORPH.name);
    play(&mut g, me, GLANCE.name, None);
    g.decide();
    assert!(g.s.knows(me, theirs));
    g.at(me, TurnStep::End);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.set_cleanup_check(false);
    g.main(them);
    let later = face_down(&mut g, them, LIGHT.name);
    g.decide();
    assert!(g.s.knows(me, theirs), "already seen");
    assert!(!g.s.knows(me, later), "the look ended with the turn");
}

fn name_of(g: &Game, slot: Slot) -> &'static str {
    g.s.card_def(&g.t, slot).expect("a card").name
}

/// Shuffling the pile hides from the opponent which cloaked creature is which card (see
/// CR 701.24a), and the controller may look at both.
#[test]
fn a_shuffled_pile_hides_which_creature_is_which() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pile = [HIDDEN.name, MASKED.name].map(|name| g.give(me, name, Zone::Battlefield));
    let cards = pile.map(|slot| name_of(&g, slot));
    play(&mut g, me, PILE.name, None);
    for slot in pile {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(slot).face(), FaceIx::DOWN_WARD);
        assert!(g.s.knows(me, slot));
        assert!(!g.s.knows(them, slot));
        assert!(cards.contains(&name_of(&g, slot)));
    }
    assert_ne!(name_of(&g, pile[0]), name_of(&g, pile[1]));
}

/// A manifested pile is shuffled as a cloaked one is, so the opponent can't tell which creature
/// is which, but its creatures have no ward and are remembered as manifested
/// (see CR 701.40a).
#[test]
fn a_manifested_pile_hides_which_creature_is_which_and_gives_no_ward() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pile = [HIDDEN.name, MASKED.name].map(|name| g.give(me, name, Zone::Battlefield));
    let cards = pile.map(|slot| name_of(&g, slot));
    play(&mut g, me, MANIFEST_PILE.name, None);
    for slot in pile {
        assert_eq!(g.s.object(slot).face(), FaceIx::DOWN);
        assert!(g.s.manifested(slot));
        assert!(g.s.knows(me, slot));
        assert!(!g.s.knows(them, slot));
        assert!(cards.contains(&name_of(&g, slot)));
    }
    assert_ne!(name_of(&g, pile[0]), name_of(&g, pile[1]));
}

/// The two cards from the library join the pile, enter tapped with the creature, and no opponent
/// learns which permanent is which card, while their controller may look at each.
#[test]
fn a_tapped_pile_takes_library_cards_and_hides_each_from_the_opponent() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let creature = g.give(me, HIDDEN.name, Zone::Battlefield);
    let mut pile: Vec<Slot> = (g.s.library(me).iter().rev().take(2)).copied().collect();
    play(&mut g, me, TAPPED_PILE.name, None);
    pile.push(creature);
    for slot in pile {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(slot).face(), FaceIx::DOWN_WARD);
        assert!(g.s.object(slot).is_tapped());
        assert!(g.s.knows(me, slot));
        assert!(!g.s.knows(them, slot));
    }
}

/// A pile of one card has no order, so the opponent still knows which card it is.
#[test]
fn a_pile_of_one_creature_hides_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let alone = g.give(me, HIDDEN.name, Zone::Battlefield);
    play(&mut g, me, PILE.name, None);
    assert!(is_down(&g, alone));
    assert!(g.s.knows(them, alone));
}

/// A rule about the opponents' permanents stops an effect and the special action on its
/// controller's turn, and neither on another player's.
#[test]
fn a_rule_keeps_opponents_permanents_face_down_on_one_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, GUARD.name, Zone::Battlefield);
    let theirs = face_down(&mut g, them, MORPH.name);
    let mine = face_down(&mut g, me, MORPH.name);
    play(&mut g, me, LIGHT.name, Some(theirs));
    assert!(is_down(&g, theirs));
    play(&mut g, me, LIGHT.name, Some(mine));
    assert!(!is_down(&g, mine), "its controller's own permanent");
    g.main(them);
    g.decide();
    assert!(index_of(&g.current(), Opt::TurnFaceUp(theirs)).is_some());
}

/// A card returned face down was neither manifested nor cloaked, so it has no ward and its
/// controller can't turn it up for its mana cost, only for a morph cost.
#[test]
fn a_creature_returned_face_down_is_not_turned_up_for_its_mana_cost() {
    let mut g = game();
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    let plain = g.give(me, PLAIN.name, Zone::Graveyard);
    let morph = g.give(me, MORPH.name, Zone::Graveyard);
    play(&mut g, me, RETURN.name, None);
    assert_eq!(g.s.object(plain).face(), FaceIx::DOWN);
    assert_eq!(g.s.object(morph).face(), FaceIx::DOWN);
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(plain)).is_none(), "{d:?}");
    assert!(index_of(&d, Opt::TurnFaceUp(morph)).is_some(), "{d:?}");
}

/// An ability sees each face-down creature that dies at the same time as its own permanent, as
/// all of them were just before they died (see CR 603.10a), and no face-up one.
#[test]
fn face_down_creatures_that_die_together_with_the_ability_are_seen() {
    let mut g = game();
    let me = g.me;
    g.give(me, MOURNER.name, Zone::Battlefield);
    face_down(&mut g, me, MORPH.name);
    face_down(&mut g, me, PLAIN.name);
    let life = g.s.player(me).life();
    play(&mut g, me, SWEEP.name, None);
    // Their controller puts them on the stack in the order they like.
    assert_eq!(g.current().kind, DecisionKind::TriggerOrder);
    g.choose(Choice(0));
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(g.s.player(me).life(), life + 2);
}

/// A card turned face up in exile may be one that a static ability counts, so what applies is
/// worked out again before the next instruction finds the creatures it affects.
#[test]
fn an_instruction_after_an_exiled_card_is_turned_face_up_finds_creatures() {
    let mut g = game();
    let me = g.me;
    let plain = g.give(me, PLAIN.name, Zone::Battlefield);
    let top = *g.s.library(me).last().expect("a library");
    play(&mut g, me, UNCOVER.name, None);
    assert_eq!(g.s.object(top).zone(), Zone::Exile);
    assert!(!is_down(&g, top));
    let keywords = g.s.derived(plain).keywords;
    assert!(keywords.contains(vellum_card::Keywords::FLYING));
}
