//! Manifest and cloak by an effect ([`Effect::Manifest`], CR 701.40 and CR 701.58): the cards
//! enter one at a time as 2/2 face-down creatures, a cloaked one with ward {2}, and can be
//! turned face up for their mana cost if they are creature cards with a mana cost.

use vellum_card::effect::build::{
    cards_in, destroy, may_choose_hidden, sequence, target, those, you,
};
use vellum_card::{
    Ability, CardDef, Effect, Face, Filter, ManaCost, Place, Players, Prompt, Purpose, TargetKind,
    TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::{Memo, StackItem, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const W: ManaCost = ManaCost::new(0, [1, 0, 0, 0, 0, 0]);

static MANIFEST_TWO_EFFECT: Effect = Effect::manifest_top(&Players::You, 2);
static CLOAK_ONE_EFFECT: Effect = Effect::cloak_top(&Players::You, 1);

/// A free sorcery: "Manifest the top two cards of your library."
static MANIFEST_TWO: CardDef = vellum_card::definition::card(
    "Test Manifest Two",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&MANIFEST_TWO_EFFECT)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free sorcery: "Cloak the top card of your library."
static CLOAK_ONE: CardDef = vellum_card::definition::card(
    "Test Cloak One",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&CLOAK_ONE_EFFECT)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free sorcery: "Put any number of cards from your hand onto the battlefield face down. They're
/// 5/5 artifact creatures."
static PUT_DOWN: CardDef = vellum_card::definition::card(
    "Test Put Down",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(vellum_card::Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Look)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
            Effect::put_face_down_as_artifacts(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 3/3 creature for {W}.
static BEAR: CardDef = vellum_card::definition::card(
    "Test Manifest Bear",
    &[Face {
        types: Types::CREATURE,
        cost: W,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A transforming card whose front face is a 1/1 creature for {W} and whose back face is a 5/5.
static WEREWOLF: CardDef = vellum_card::card_with_shape(
    "Test Manifest Werewolf",
    vellum_card::definition::Shape::Transforming,
    &[
        Face::EMPTY
            .named("Test Manifest Werewolf")
            .cost(W)
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .for_shape(vellum_card::definition::Shape::Transforming, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Manifest Wolf")
            .types(Types::CREATURE)
            .power_toughness(5, 5)
            .for_shape(vellum_card::definition::Shape::Transforming, FaceIx::BACK),
    ],
);

/// An instant for {W}, which manifested can't be turned face up.
static TRICK: CardDef = vellum_card::definition::card(
    "Test Manifest Trick",
    &[Face {
        types: Types::INSTANT,
        cost: W,
        abilities: &[Ability::spell().effect(&MANIFEST_TWO_EFFECT)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A free instant: "Destroy target creature."
static KILL: CardDef = vellum_card::definition::card(
    "Test Manifest Kill",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )])
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MANIFEST_TWO,
    &CLOAK_ONE,
    &PUT_DOWN,
    &BEAR,
    &TRICK,
    &KILL,
    &WEREWOLF,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (1, MANIFEST_TWO.name),
            (1, CLOAK_ONE.name),
            (1, PUT_DOWN.name),
            (3, BEAR.name),
            (2, TRICK.name),
            (2, KILL.name),
            (1, WEREWOLF.name),
        ],
        Profile::EXACT,
    )
}

/// Casts the free sorcery `name` from hand and resolves it.
fn resolve_sorcery(g: &mut Game, name: &str) {
    let me = g.me;
    let spell = g.give(me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

fn manifested_memo(g: &Game, slot: Slot) -> bool {
    g.s.memos(slot)
        .iter()
        .any(|m| matches!(m, Memo::Manifested))
}

fn offers_turning_up(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    index_of(&d, Opt::TurnFaceUp(slot)).is_some()
}

/// Casts the opponent's free "Destroy target creature." at `at`, and stops once a player has
/// priority. Returns how many entries are on the stack then.
fn kill_at(g: &mut Game, at: Slot) -> usize {
    let them = g.them;
    let kill = g.give(them, KILL.name, Zone::Hand);
    g.main(them);
    g.pick(cast(kill));
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        let choice = object_index(&d, at).unwrap_or(Choice(0));
        g.choose(choice);
    }
    g.s.stack().len()
}

#[test]
fn manifesting_two_cards_puts_each_top_card_face_down_in_turn() {
    let mut g = game();
    let me = g.me;
    g.main(me);
    let second = g.on_top(me, TRICK.name);
    let first = g.on_top(me, BEAR.name);
    let library = g.s.library(me).len();
    resolve_sorcery(&mut g, MANIFEST_TWO.name);
    for slot in [first, second] {
        let o = g.s.object(slot);
        assert_eq!((o.zone(), o.face()), (Zone::Battlefield, FaceIx::DOWN));
        assert!(manifested_memo(&g, slot));
        assert!(g.s.manifested(slot));
        assert_eq!(g.s.controller(slot), me);
    }
    // The sorcery itself came from the library too.
    assert_eq!(g.s.library(me).len(), library - 3);
}

#[test]
fn a_manifested_creature_card_turns_face_up_for_its_mana_cost_and_an_instant_never() {
    let mut g = game();
    let me = g.me;
    g.main(me);
    g.give(me, LAND.name, Zone::Battlefield);
    let trick = g.on_top(me, TRICK.name);
    let bear = g.on_top(me, BEAR.name);
    resolve_sorcery(&mut g, MANIFEST_TWO.name);
    assert!(!offers_turning_up(&mut g, trick), "CR 701.40g");
    assert!(offers_turning_up(&mut g, bear));
    g.pick(Opt::TurnFaceUp(bear));
    assert_eq!(g.s.object(bear).face(), FaceIx::FRONT);
}

#[test]
fn manifest_and_cloak_allow_a_printed_zero_but_not_an_absent_mana_cost() {
    use vellum_card_names::names::{
        CRYPTIC_COAT, DRYAD_ARBOR, MASTERY_OF_THE_UNSEEN, ORNITHOPTER, PLAINS,
    };

    // Cryptic Coat enables the face with ward. The Plains stay in the library.
    let deck = &[
        (12, PLAINS),
        (1, CRYPTIC_COAT),
        (1, MASTERY_OF_THE_UNSEEN),
        (1, ORNITHOPTER),
        (1, DRYAD_ARBOR),
    ];
    for face in [FaceIx::DOWN, FaceIx::DOWN_WARD] {
        let mut g = Game::with(&crate::REAL_CARDS, deck, Profile::EXACT);
        let me = g.me;
        let mastery = g.give(me, MASTERY_OF_THE_UNSEEN, Zone::Battlefield);
        let thopter = g.give(me, ORNITHOPTER, Zone::Battlefield);
        g.s.board().set_face(thopter, face);
        g.s.board().remember(thopter, Memo::Manifested).unwrap();

        let life = g.s.player(me).life();
        assert!(offers_turning_up(&mut g, thopter));
        g.pick(Opt::TurnFaceUp(thopter));
        assert_eq!(g.s.object(thopter).face(), FaceIx::FRONT);
        assert_eq!(g.s.stack().len(), 1);
        assert!(matches!(
            g.s.stack()[0].item,
            StackItem::Triggered { of, .. } if of.source == Some(g.s.object_ref(mastery))
        ));
        assert_eq!(g.s.player(me).life(), life);
        g.pass_both();
        assert_eq!(g.s.player(me).life(), life + 1);

        let arbor = g.give(me, DRYAD_ARBOR, Zone::Battlefield);
        g.s.board().set_face(arbor, face);
        g.s.board().remember(arbor, Memo::Manifested).unwrap();
        assert!(!offers_turning_up(&mut g, arbor));
    }
}

#[test]
fn a_cloaked_permanent_has_ward_two_until_it_turns_face_up() {
    let mut g = game();
    let me = g.me;
    g.main(me);
    g.give(me, LAND.name, Zone::Battlefield);
    let bear = g.on_top(me, BEAR.name);
    resolve_sorcery(&mut g, CLOAK_ONE.name);
    assert_eq!(g.s.object(bear).face(), FaceIx::DOWN_WARD);
    assert!(manifested_memo(&g, bear));
    assert_eq!(kill_at(&mut g, bear), 2, "the ward trigger is on the stack");

    let mut g = game();
    let me = g.me;
    g.main(me);
    g.give(me, LAND.name, Zone::Battlefield);
    let bear = g.on_top(me, BEAR.name);
    resolve_sorcery(&mut g, CLOAK_ONE.name);
    g.pick(Opt::TurnFaceUp(bear));
    assert_eq!(g.s.object(bear).face(), FaceIx::FRONT);
    assert_eq!(kill_at(&mut g, bear), 1, "no ward once face up");
}

#[test]
fn a_copy_of_a_cloaked_permanent_is_a_two_two_with_ward() {
    let mut g = game();
    let me = g.me;
    g.main(me);
    let bear = g.on_top(me, BEAR.name);
    resolve_sorcery(&mut g, CLOAK_ONE.name);
    let (card, face) = g.s.definition(bear).record(&g.t);
    let copied = g.t.def(card).face(face);
    assert!(std::ptr::eq(
        g.t.def(card),
        &raw const vellum_card::FACE_DOWN_WARD_CARD
    ));
    assert_eq!((copied.power, copied.toughness), (Some(2), Some(2)));
    assert!(copied.abilities.iter().any(|a| a.ward_cost().is_some()));
}

#[test]
fn a_face_down_permanent_with_no_memo_reads_as_manifested_as_manifest_dread_leaves_it() {
    let mut g = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    g.s.board().set_face(bear, FaceIx::DOWN);
    assert!(g.s.memos(bear).iter().next().is_none());
    assert!(g.s.manifested(bear));
    g.s.board().remember(bear, Memo::Morphed).unwrap();
    assert!(!g.s.manifested(bear));
}

#[test]
fn a_manifested_double_faced_card_turns_up_front_face_up() {
    let mut g = game();
    let me = g.me;
    g.main(me);
    g.give(me, LAND.name, Zone::Battlefield);
    let werewolf = g.on_top(me, WEREWOLF.name);
    resolve_sorcery(&mut g, CLOAK_ONE.name);
    assert!(
        offers_turning_up(&mut g, werewolf),
        "its front face's mana cost"
    );
    g.pick(Opt::TurnFaceUp(werewolf));
    assert_eq!(g.s.object(werewolf).face(), FaceIx::FRONT, "CR 712.12a");
    assert_eq!(g.s.power(&g.t, werewolf), 1);
}

/// The cards enter at the same time as 5/5 artifact creatures, hidden from the opponent even where
/// they had seen the hand, and a creature card among them can't be turned up for its mana cost.
#[test]
fn cards_put_down_as_artifacts_are_hidden_and_not_manifested() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    g.give(me, LAND.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Hand);
    let trick = g.give(me, TRICK.name, Zone::Hand);
    let kept = g.give(me, KILL.name, Zone::Hand);
    for slot in [bear, trick, kept] {
        g.s.board().set_known(them, slot, true);
    }
    resolve_sorcery(&mut g, PUT_DOWN.name);
    g.pick(Opt::Object(bear));
    g.pick(Opt::Object(trick));
    g.pick(Opt::Done);
    for slot in [bear, trick] {
        let o = g.s.object(slot);
        assert_eq!(
            (o.zone(), o.face()),
            (Zone::Battlefield, FaceIx::DOWN_ARTIFACT_5_5)
        );
        assert_eq!((g.s.power(&g.t, slot), g.s.toughness(&g.t, slot)), (5, 5));
        assert_eq!(
            g.s.types(&g.t, slot),
            Types::ARTIFACT.union(Types::CREATURE)
        );
        assert!(g.s.knows(me, slot) && !g.s.manifested(slot));
        let (card, face) = g.s.definition(slot).record(&g.t);
        assert!(std::ptr::eq(
            g.t.def(card),
            &raw const vellum_card::FACE_DOWN_ARTIFACT_5_5_CARD
        ));
        assert_eq!(face, FaceIx::FRONT);
    }
    for slot in [bear, trick, kept] {
        assert!(
            !g.s.knows(them, slot),
            "which cards left the hand is hidden"
        );
    }
    assert!(!offers_turning_up(&mut g, bear), "it was not manifested");
}
