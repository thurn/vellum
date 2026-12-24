//! What cards do with face-down permanents besides turning them up for a cost: a player looks at
//! their opponents' ([`PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`]), an effect turns one face up
//! ([`vellum_card::Effect::TurnFaceUp`]) or down ([`vellum_card::Effect::TurnFaceDown`]), an Aura keeps one face down
//! ([`Governed::TurnFaceUp`]), and the turn remembers who played one
//! (`Condition::FaceDownPlay`). Tested through decisions with test-only cards.

use vellum_card::card_with_shape;
use vellum_card::definition::Shape;
use vellum_card::phrases::ATTACHED_CANT_BE_TURNED_FACE_UP;
use vellum_card::prelude::{
    Ability, CardDef, CastingOption, Condition, Cost, Face, Filter, Governed, LayerSpec, ManaCost,
    Modification, Objects, PlayerRules, Players, RuleChange, Subtype, Subtypes, TargetSpec,
    Trigger, Types, When, card, gain_life, if_then, target, turn_face_down, turn_face_up, you,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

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

static CARDS: CardTable = CardTable::new(&[
    &LAND, &CAMERA, &BURIAL, &MORPH, &LIGHT, &ASKER, &LID, &DUSK, &PLAIN, &TWO_FACED,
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
    g.pick(Opt::Cast {
        slot: card,
        face: FaceIx::DOWN,
        costs: Castings::NONE,
    });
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
