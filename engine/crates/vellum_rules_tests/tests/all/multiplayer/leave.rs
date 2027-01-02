//! Leaving a game that goes on (CR 800.4): the examples of CR 800.4a, what is no longer done
//! for or by a player who has left (CR 800.4b to 800.4i), a turn whose active player leaves
//! (CR 800.4j), and how the game ends once players have left (CR 104.2a, CR 104.4a). Each game
//! seats four players, P0 to P3, unless the test says otherwise.

use vellum_card::effect::build::creature;
use vellum_card::effect::build::{
    carried_object, choose, create_copy, defending_player, delay_with, exile, gain_life, modify,
    permanents_controlled_by, return_to_battlefield, sequence, target, those, unless, you,
};
use vellum_card::{
    Amount, Cost, CostPart, Duration, Effect, LayerSpec, Objects, PlayerDesignation, Players,
    Prompt, Purpose, Trigger,
};

mod crown;
mod durations;
mod last_spell;
mod together;

use crate::LAND;
use crate::facade::card::{
    Ability, CardDef, Face, FaceAbility, FaceIx, Modification, SpecIx, Subtype, SubtypeWords,
    Subtypes, TargetSpec, Types,
};
use crate::facade::game::Game;
use crate::facade::ids::{LargeCardIx, Seat};
use crate::facade::replacement::event::Event;
use crate::facade::resolution::Resolution;
use crate::facade::state::{
    AbilityRef, ObjectRef, StackEntry, StackItem, Target, TurnStep, Zone, ZoneKey,
};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Outcome, Profile,
    Replay, Scratch, State, Step, apply, concede, next,
};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;

type Slot = <Large as crate::facade::Layout>::Slot;

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static MYR: CardDef = CardDef {
    name: "Test Myr",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Mind Control's shape: "Enchant creature. You control enchanted creature."
static MIND_CONTROL: CardDef = CardDef {
    name: "Test Mind Control",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::Control],
            }),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A Curse's shape: "Enchant player."
static CURSE: CardDef = CardDef {
    name: "Test Curse",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        abilities: &[Ability::spell().target(&TargetSpec::player())],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An artifact standing in for Genesis Chamber, whose tokens the test places itself.
static CHAMBER: CardDef = CardDef {
    name: "Test Chamber",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static SLIDE_EXILE: Ability = Ability::activated(vellum_card::Cost::NONE)
    .targeting(&[TargetSpec::creature()])
    .effect(&sequence(&[exile(target()), delay_with(1, those())]));

/// Astral Slide's shape: "Exile target creature. Return that card to the battlefield under its
/// owner's control at the beginning of the next end step."
static SLIDE: CardDef = CardDef {
    name: "Test Slide",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            SLIDE_EXILE,
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&return_to_battlefield(carried_object())),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever this creature attacks, you gain 3 life unless defending player pays 2 life."
static TOLLER: CardDef = CardDef {
    name: "Test Toller",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::ATTACKS).effect(&unless(
            &gain_life(you(), 3),
            defending_player(),
            Cost::of_parts(&[CostPart::Life(2)]),
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Whenever this creature attacks, defending player chooses a creature you control. Tap it."
static PICKER: CardDef = CardDef {
    name: "Test Picker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            choose(
                defending_player(),
                permanents_controlled_by(&Players::You, creature()),
                Prompt::new(Purpose::Choose),
            ),
            Effect::Tap(those()),
        ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &MYR,
    &MIND_CONTROL,
    &CHAMBER,
    &SLIDE,
    &TOLLER,
    &PICKER,
    &CURSE,
    &durations::WARNER,
    &durations::HAZE,
    &durations::SHIELDS,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (1, "Test Myr"),
    (1, "Test Mind Control"),
    (1, "Test Chamber"),
    (1, "Test Slide"),
    (1, "Test Toller"),
    (1, "Test Picker"),
    (1, "Test Curse"),
    (1, "Test Warner"),
    (1, "Test Haze"),
    (1, "Test Shields"),
];

/// Act of Treason's control change: "Gain control of target creature until end of turn."
static TREASON: Ability = Ability::activated(vellum_card::Cost::NONE)
    .targeting(&[TargetSpec::creature()])
    .effect(&modify(
        target(),
        &[Modification::Control],
        Duration::EndOfTurn,
    ));

struct Pod {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

/// A game of `seats` seats at P0's first precombat main phase, P0 holding priority.
fn pod(seats: usize) -> Pod {
    pod_of(seats, &CARDS, DECK)
}

/// [`pod`] with `deck` of `cards` for each player.
fn pod_of(seats: usize, cards: &'static CardTable, deck: &Decklist) -> Pod {
    let decks = vec![deck; seats];
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, cards, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    Pod {
        t,
        s,
        x: Scratch::recording(),
    }
}

impl Pod {
    /// Puts a card named `name` of `owner`'s onto the battlefield, from their library or hand.
    fn put(&mut self, owner: Seat, name: &str) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        self.refresh();
        slot
    }

    fn refresh(&mut self) {
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    /// The next decision, with state-based actions performed.
    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn concede(&mut self, player: Seat) {
        concede(&mut self.s, &self.t, &mut self.x, player);
    }

    fn zone(&self, slot: Slot) -> Zone {
        self.s.object(slot).zone()
    }

    /// Resolves `ability` of the permanent `source`, controlled by its owner, with `target`
    /// its one object target.
    fn resolve(&mut self, source: Slot, ability: &'static Ability, target: Slot) {
        let controller = self.s.object(source).owner().unwrap();
        self.resolve_as(source, controller, ability, Some(target));
    }

    /// Resolves `ability`, the first of the permanent `source`'s, controlled by `controller`,
    /// with `target` its one object target if it has one.
    fn resolve_as(
        &mut self,
        source: Slot,
        controller: Seat,
        ability: &'static Ability,
        target: Option<Slot>,
    ) {
        let source = self.s.object_ref(source);
        let card = self.s.copiable(source.slot).record(&self.t).0;
        let ability_ix = self.t.def(card).faces[0]
            .abilities
            .iter()
            .position(|a| std::ptr::eq(a, ability))
            .unwrap_or(0);
        let mut entry = StackEntry::<Large>::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(source),
                card,
                face: FaceIx::default(),
                ability: FaceAbility::own(ability_ix as u8),
                controller: controller.into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        });
        if let Some(target) = target {
            let target: ObjectRef<Large> = self.s.object_ref(target);
            entry.targets.push(Target::object(SpecIx::new(0), target));
        }
        let legal = crate::facade::stack::resolve::legal_targets(&self.s, &self.t, &entry, ability);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut game = Game::new(&mut self.s, &self.t, &mut self.x.events);
        let flow = crate::facade::interpret::resolve(&mut game, &mut resolution);
        assert!(resolution.question.is_none());
        assert_eq!(crate::facade::interpret::finish(&mut game, flow), Ok(false));
        self.refresh();
    }

    /// Answers `d` with the option `opt`.
    fn pick(&mut self, d: &Decision<Large>, opt: Opt<Large>) {
        let i = (0..d.len() as u16)
            .find(|&i| d.candidates.option(Choice(i)) == Some(opt))
            .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
    }

    /// Passes priority until a decision that is not priority, or until `until` holds as a
    /// player receives priority, and returns that decision.
    fn pass_until(&mut self, until: impl Fn(&State<Large>) -> bool) -> Decision<Large> {
        for _ in 0..500 {
            let d = self.decide();
            if d.kind != DecisionKind::Priority || until(&self.s) {
                return d;
            }
            self.pick(&d, Opt::Pass);
        }
        panic!("passing never got there");
    }

    /// Has P0 attack `player` with `creature` and no other creature, and returns the first
    /// decision after the declaration. A player who would only pass is not asked, so the tests
    /// that stop there give P1 an ability to activate ([`Pod::hold`]).
    fn attack(&mut self, creature: Slot, player: Seat) -> Decision<Large> {
        let d = self.pass_until(|_| false);
        assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
        self.pick(&d, Opt::attack(creature));
        let aim = self.decide();
        assert_eq!(aim.kind, DecisionKind::AttackTarget);
        self.pick(&aim, Opt::AttackPlayer(player));
        loop {
            let d = self.decide();
            if d.kind != DecisionKind::Attacker {
                return d;
            }
            self.pick(&d, Opt::Done);
        }
    }

    /// Gives P1 an ability they may activate at any time, so that they are asked at each
    /// priority rather than passed for.
    fn hold(&mut self) {
        self.put(Seat::P1, "Test Slide");
    }

    fn life(&self, player: Seat) -> i64 {
        self.s.player(player).life().to_i64()
    }

    /// Whether the events since the last drain say `player` left the game.
    fn left_game(&mut self, player: Seat) -> bool {
        (self.x.events.drain().into_iter())
            .any(|e| matches!(e, Event::LeftGame { player: p, .. } if p == player))
    }
}

/// CR 800.4a: Alex (P0) casts Mind Control on Bianca's (P1) creature. If Alex leaves the game,
/// so does Mind Control, and the creature reverts to Bianca's control.
#[test]
fn when_the_mind_control_player_leaves_the_creature_reverts_to_its_owner() {
    let mut g = pod(4);
    let bear = g.put(Seat::P1, "Test Bear");
    let aura = g.put(Seat::P0, "Test Mind Control");
    g.s.board().attach(aura, bear);
    g.refresh();
    assert_eq!(g.s.controller(bear), Seat::P0);
    g.concede(Seat::P0);
    assert!(g.left_game(Seat::P0));
    assert_eq!(g.s.outcome(), None);
    assert!(!g.s.players().contains(Seat::P0));
    assert_eq!(g.zone(aura), Zone::Nowhere);
    assert_eq!(g.zone(bear), Zone::Battlefield);
    assert_eq!(g.s.controller(bear), Seat::P1);
    // Every card P0 owned has left the game.
    for zone in [Zone::Library, Zone::Hand, Zone::Battlefield] {
        assert!(g.s.zone(ZoneKey::Of(Seat::P0, zone)).is_empty(), "{zone:?}");
    }
}

/// CR 800.4a: if, instead, Bianca leaves the game, so does her creature, and Mind Control is
/// put into Alex's graveyard.
#[test]
fn when_the_creatures_owner_leaves_mind_control_goes_to_the_graveyard() {
    let mut g = pod(4);
    let bear = g.put(Seat::P1, "Test Bear");
    let aura = g.put(Seat::P0, "Test Mind Control");
    g.s.board().attach(aura, bear);
    g.refresh();
    g.concede(Seat::P1);
    assert_eq!(g.zone(bear), Zone::Nowhere);
    // State-based actions put the Aura attached to nothing into its owner's graveyard.
    g.decide();
    assert_eq!(g.zone(aura), Zone::Graveyard);
    assert!(
        g.s.zone(ZoneKey::Of(Seat::P0, Zone::Graveyard))
            .contains(aura)
    );
}

/// CR 800.4a: Alex casts Act of Treason on Bianca's creature. If Alex leaves the game, the
/// control-changing effect ends and the creature reverts to Bianca's control.
#[test]
fn when_the_act_of_treason_player_leaves_the_control_change_ends() {
    let mut g = pod(4);
    let bear = g.put(Seat::P1, "Test Bear");
    let source = g.put(Seat::P0, "Test Land");
    g.resolve(source, &TREASON, bear);
    assert_eq!(g.s.controller(bear), Seat::P0);
    g.concede(Seat::P0);
    assert_eq!(g.zone(bear), Zone::Battlefield);
    assert_eq!(g.s.controller(bear), Seat::P1);
    assert_eq!(g.s.object(bear).owner(), Some(Seat::P1));
}

/// CR 800.4a: Alex casts Bribery, putting a creature from Bianca's library onto the battlefield
/// under Alex's control. If Bianca leaves the game, the creature leaves too; if Alex leaves,
/// it is exiled.
#[test]
fn a_bribed_creature_leaves_with_its_owner_and_is_exiled_with_its_controller() {
    for (leaver, zone) in [(Seat::P1, Zone::Nowhere), (Seat::P0, Zone::Exile)] {
        let mut g = pod(4);
        let angel = g.put(Seat::P1, "Test Bear");
        // It entered the battlefield under P0's control.
        g.s.board().set_controller(angel, Seat::P0);
        g.refresh();
        assert_eq!(g.s.controller(angel), Seat::P0);
        g.concede(leaver);
        assert_eq!(g.zone(angel), zone, "when {leaver:?} leaves");
        if zone == Zone::Exile {
            assert!(g.s.zone(ZoneKey::Of(Seat::P1, Zone::Exile)).contains(angel));
        }
    }
}

/// CR 800.4a and 800.4c: a creature of Carol's (P3) entered under Bianca's (P1) control, as
/// Bribery puts one onto the battlefield, and Alex (P2) took it with Act of Treason. Bianca
/// leaves: the creature stays, since Alex controls it. When the Treason effect ends at
/// cleanup, its default controller has left, so it is exiled. Six seats go the same way.
#[test]
fn a_creature_another_player_took_stays_until_the_control_change_ends() {
    for seats in [4, 6] {
        let mut g = pod(seats);
        let bear = g.put(Seat::P3, "Test Bear");
        g.s.board().set_controller(bear, Seat::P1);
        g.refresh();
        let source = g.put(Seat::P2, "Test Bear");
        g.resolve(source, &TREASON, bear);
        assert_eq!(g.s.controller(bear), Seat::P2);
        g.concede(Seat::P1);
        assert_eq!(g.zone(bear), Zone::Battlefield, "{seats} seats");
        assert_eq!(g.s.controller(bear), Seat::P2);
        // Everyone passes until the turn ends.
        for _ in 0..200 {
            if g.s.turn().number() > 1 {
                break;
            }
            g.decide();
            crate::facade::apply(
                &mut g.s,
                &g.t,
                &mut g.x,
                &mut Replay,
                crate::facade::Choice(0),
            );
        }
        assert!(g.s.turn().number() > 1);
        assert_eq!(g.zone(bear), Zone::Exile, "{seats} seats");
        assert!(g.s.zone(ZoneKey::Of(Seat::P3, Zone::Exile)).contains(bear));
    }
}

/// CR 800.4a: Alex controls Genesis Chamber, whose Myr tokens are created by each entering
/// creature's controller. If Alex leaves, the Myr tokens Alex created leave, and those other
/// players created stay.
#[test]
fn tokens_leave_with_the_player_who_created_them() {
    let mut g = pod(4);
    let chamber = g.put(Seat::P0, "Test Chamber");
    let myr = g.t.index_named::<LargeCardIx>("Test Myr").unwrap();
    let mut board = g.s.board();
    let alex_myr = board
        .place_token(Seat::P0, myr, FaceIx::FRONT, &[])
        .unwrap();
    let carol_myr = board
        .place_token(Seat::P2, myr, FaceIx::FRONT, &[])
        .unwrap();
    g.refresh();
    g.concede(Seat::P0);
    assert_eq!(g.zone(chamber), Zone::Nowhere);
    assert_eq!(g.zone(alex_myr), Zone::Nowhere);
    assert_eq!(g.zone(carol_myr), Zone::Battlefield);
    assert_eq!(g.s.controller(carol_myr), Seat::P2);
}

/// A player who concedes while a question is open leaves before state-based actions are
/// performed again, so their Curse is unattached as they leave, and goes to the graveyard at
/// the next check (CR 704.5m).
#[test]
fn a_curse_on_a_player_who_leaves_is_attached_to_nothing() {
    let mut g = pod(4);
    let curse = g.put(Seat::P0, "Test Curse");
    let permanent = g.s.permanent_at(curse).unwrap();
    g.s.attach_to_player(permanent, Seat::P1);
    g.refresh();
    g.concede(Seat::P1);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    g.decide();
    assert_eq!(g.zone(curse), Zone::Graveyard);
}

/// A token that is a copy leaves the game with its owner, and its copy effect ends: the next
/// token in its slot is not that copy.
#[test]
fn a_copy_token_leaves_no_copy_effect_behind() {
    static COPY: Ability = Ability::activated(vellum_card::Cost::NONE)
        .targeting(&[TargetSpec::creature()])
        .effect(&create_copy(you(), target()));
    let mut g = pod(4);
    let source = g.put(Seat::P0, "Test Land");
    let bear = g.put(Seat::P2, "Test Bear");
    g.resolve_as(source, Seat::P0, &COPY, Some(bear));
    g.concede(Seat::P0);
    let myr = g.t.index_named::<LargeCardIx>("Test Myr").unwrap();
    let mut board = g.s.board();
    let token = board
        .place_token(Seat::P2, myr, FaceIx::FRONT, &[])
        .unwrap();
    g.refresh();
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    assert_eq!(g.s.definition_name(&g.t, token), "Test Myr");
}

/// CR 800.4b: "If a token would be created under the control of a player who has left the
/// game, no token is created." And "If an object would change to the control of a player who
/// has left the game, it doesn't." An ability P1 controlled resolves after P1 has left: its token is not
/// created, and Act of Treason's control change does not happen.
#[test]
fn no_token_or_control_goes_to_a_player_who_has_left() {
    static MAKE_MYR: Ability =
        Ability::activated(vellum_card::Cost::NONE).effect(&Effect::CreateTokens {
            player: Players::You,
            token: &MYR,
            count: Amount::Fixed(1),
            arrival: vellum_card::Arrival::NONE,
        });
    let mut g = pod(4);
    let source = g.put(Seat::P0, "Test Land");
    let bear = g.put(Seat::P2, "Test Bear");
    g.concede(Seat::P1);
    let before = g.s.permanents_with_derived().count();
    g.resolve_as(source, Seat::P1, &MAKE_MYR, None);
    assert_eq!(
        g.s.permanents_with_derived().count(),
        before,
        "a token was created"
    );
    g.resolve_as(source, Seat::P1, &TREASON, Some(bear));
    assert_eq!(g.s.controller(bear), Seat::P2);
    // The same abilities for P3, still in the game, do both.
    g.resolve_as(source, Seat::P3, &MAKE_MYR, None);
    assert_eq!(g.s.permanents_with_derived().count(), before + 1);
    g.resolve_as(source, Seat::P3, &TREASON, Some(bear));
    assert_eq!(g.s.controller(bear), Seat::P3);
}

/// CR 800.4d: "If a triggered ability that would be controlled by a player who has left the
/// game would be put onto the stack, it isn't put on the stack." Its example: Astral Slide's
/// controller exiles a creature and leaves the game before the end step, so the creature is
/// never returned. Here P0 exiles P1's creature, concedes, and the turn goes on to its end.
#[test]
fn a_delayed_trigger_of_a_player_who_has_left_never_returns_the_exiled_card() {
    let mut g = pod(4);
    let slide = g.put(Seat::P0, "Test Slide");
    let bear = g.put(Seat::P1, "Test Bear");
    g.resolve(slide, &SLIDE_EXILE, bear);
    assert_eq!(g.zone(bear), Zone::Exile);
    g.concede(Seat::P0);
    g.pass_until(|s| s.turn().number() > 1);
    assert_eq!(g.zone(bear), Zone::Exile);
}

/// CR 800.4e: "If combat damage would be assigned to a player who has left the game, that
/// damage isn't assigned." P0's creature attacks P2, who concedes in the declare blockers step:
/// combat goes on, and no player is dealt its damage.
#[test]
fn combat_damage_to_a_player_who_has_left_is_not_assigned() {
    let mut g = pod(4);
    g.hold();
    let bear = g.put(Seat::P0, "Test Bear");
    g.attack(bear, Seat::P2);
    let d = g.pass_until(|s| s.turn().step() == TurnStep::DeclareBlockers);
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    g.concede(Seat::P2);
    g.pass_until(|s| s.turn().step() == TurnStep::PostcombatMain);
    for player in [Seat::P1, Seat::P2, Seat::P3] {
        assert_eq!(g.life(player), 20, "{player:?}");
    }
}

/// CR 800.4f: "If an object requires a player who has left the game to pay a cost or choose
/// whether to pay a cost, that cost is not paid." P0's attacker triggers: "you gain 3 life
/// unless defending player pays 2 life." The defending player, P3, leaves before it resolves:
/// nobody is asked about the cost, and P0 gains the life.
#[test]
fn a_cost_a_player_who_has_left_would_pay_is_not_paid() {
    let mut g = pod(4);
    g.hold();
    let toller = g.put(Seat::P0, "Test Toller");
    let d = g.attack(toller, Seat::P3);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P1));
    assert!(!g.s.stack().is_empty());
    g.concede(Seat::P3);
    let d = g.pass_until(|s| s.turn().step() != TurnStep::DeclareAttackers);
    assert_eq!(
        d.kind,
        DecisionKind::Priority,
        "a question about the cost: {d:?}"
    );
    assert_eq!(g.life(Seat::P0), 23);
}

/// CR 800.4g: "If an object requires a player who has left the game to make a choice other than
/// whether to pay a cost, the controller of the object chooses another player to make that
/// choice. If the original choice was to be made by an opponent of the controller of the object,
/// that player chooses another opponent if possible." P0's attacker triggers: "defending player
/// chooses a creature you control." The defending player, P3, leaves before it resolves. The
/// next player in turn order after P3 is P0, but P0 is no opponent of their own, so the next
/// opponent, P1, chooses.
#[test]
fn a_choice_of_an_opponent_who_has_left_goes_to_another_opponent() {
    let mut g = pod(4);
    let picker = g.put(Seat::P0, "Test Picker");
    let bear = g.put(Seat::P0, "Test Bear");
    g.hold();
    let d = g.attack(picker, Seat::P3);
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P1));
    assert!(!g.s.stack().is_empty());
    g.concede(Seat::P3);
    let d = g.pass_until(|_| false);
    assert_eq!(d.kind, DecisionKind::ChooseObject, "{d:?}");
    assert_eq!((d.player, d.decider), (Seat::P1, Seat::P1));
    let c = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| d.candidates.object(c) == Some(bear))
        .expect("the bear is offered");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, c);
    assert!(g.s.object(bear).is_tapped());
}

/// CR 800.4h: "If a rule requires a player who has left the game to make a choice, the next
/// player in turn order makes that choice." Each decision of a departed player goes to the next
/// player still in the game, around the table past others who have left.
#[test]
fn a_choice_a_rule_asks_of_a_player_who_has_left_goes_to_the_next_player() {
    let mut g = pod(4);
    g.concede(Seat::P2);
    assert_eq!(g.s.decider(Seat::P2), Seat::P3);
    g.concede(Seat::P3);
    assert_eq!(g.s.decider(Seat::P2), Seat::P0);
    assert_eq!(g.s.decider(Seat::P3), Seat::P0);
    assert_eq!(g.s.decider(Seat::P1), Seat::P1);
}

/// CR 800.4i: of a player who has left the game, "the effect uses the last known information
/// about that player before they left the game." P2 had
/// 7 life as they conceded: they are no longer among the players, but are still seated, with the
/// life they had.
#[test]
fn what_was_last_known_of_a_player_who_has_left_stays_known() {
    let mut g = pod(4);
    g.s.board().set_life(Seat::P2, 7);
    g.concede(Seat::P2);
    assert!(!g.s.players().contains(Seat::P2));
    assert!(g.s.seated().contains(Seat::P2));
    assert_eq!(g.life(Seat::P2), 7);
}

/// CR 800.4j: the active player leaves during their turn. The turn goes on without an active
/// player: the next player in turn order receives priority, and the next turn is theirs
/// (CR 800.4k: the departed player's turns don't begin).
#[test]
fn a_turn_whose_active_player_leaves_goes_on_and_the_next_player_takes_the_next_turn() {
    let mut g = pod(4);
    assert_eq!(g.s.turn().priority(), Seat::P0);
    g.concede(Seat::P0);
    assert_eq!(g.s.turn().active(), Seat::P0);
    assert_eq!(g.s.turn().priority(), Seat::P1);
    // A player who would only pass is not asked, so the first decision may be a later
    // player's, but never the departed player's.
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_ne!(d.player, Seat::P0);
    // Everyone left passes until the next turn begins: the turns' first steps say whose turn
    // each was.
    let mut actives = Vec::new();
    for _ in 0..200 {
        for e in g.x.events.drain() {
            if let Event::StepBegins { turn, active, .. } = e
                && actives.last() != Some(&(turn, active))
            {
                actives.push((turn, active));
            }
        }
        if g.s.turn().number() > 1 {
            break;
        }
        let d = g.decide();
        assert_ne!(d.player, Seat::P0, "a decision for the player who left");
        crate::facade::apply(
            &mut g.s,
            &g.t,
            &mut g.x,
            &mut Replay,
            crate::facade::Choice(0),
        );
    }
    let next = actives.iter().find(|&&(turn, _)| turn == 2);
    assert_eq!(next, Some(&(2, Seat::P1)), "{actives:?}");
    assert!(
        actives
            .iter()
            .all(|&(turn, active)| turn == 1 || active != Seat::P0),
        "a turn of the player who left began: {actives:?}"
    );
}

/// CR 800.4k: "If a player who has left the game would begin a turn, that turn doesn't begin."
/// In a game of five, P1 and P3 leave during P0's turn. The turns that follow are P2's, P4's
/// and P0's again, skipping both seats that left.
#[test]
fn turns_skip_every_player_who_has_left() {
    let mut g = pod(5);
    g.concede(Seat::P1);
    g.concede(Seat::P3);
    let mut actives = Vec::new();
    for _ in 0..2000 {
        for e in g.x.events.drain() {
            if let Event::StepBegins { turn, active, .. } = e
                && actives.last() != Some(&(turn, active))
            {
                actives.push((turn, active));
            }
        }
        if g.s.turn().number() > 4 {
            break;
        }
        let d = g.decide();
        assert!(
            ![Seat::P1, Seat::P3].contains(&d.player),
            "a decision for a player who left"
        );
        crate::facade::apply(
            &mut g.s,
            &g.t,
            &mut g.x,
            &mut Replay,
            crate::facade::Choice(0),
        );
    }
    let turns: Vec<Seat> = (2..=4)
        .map(|n| {
            let found = actives.iter().find(|&&(turn, _)| turn == n);
            found.expect("the turn began").1
        })
        .collect();
    assert_eq!(turns, [Seat::P2, Seat::P4, Seat::P0], "{actives:?}");
}

/// CR 726.4: "If the monarch leaves the game, the active player becomes the monarch at the same
/// time as that player leaves the game. If the active player is leaving the game or if there is
/// no active player, the next player in turn order who can become the monarch becomes the
/// monarch." P2 is the monarch and leaves during P0's turn, so P0 becomes the monarch. Then P0,
/// the active player, leaves, and P1, next in turn order, becomes the monarch.
#[test]
fn the_monarch_passes_to_the_active_player_and_then_to_the_next_as_they_leave() {
    let mut g = pod(4);
    g.s.take_designation(Seat::P2, PlayerDesignation::Monarch);
    g.concede(Seat::P2);
    assert_eq!(g.s.holder(PlayerDesignation::Monarch), Some(Seat::P0));
    g.concede(Seat::P0);
    assert_eq!(g.s.turn().active(), Seat::P0);
    assert_eq!(g.s.holder(PlayerDesignation::Monarch), Some(Seat::P1));
}

/// CR 104.2a: "A player still in the game wins the game if that player's opponents have all
/// left the game." The players leave one at a time; the game goes on until one is left. Six
/// seats go through the same path.
#[test]
fn the_last_player_left_wins() {
    for seats in [4, 6] {
        let mut g = pod(seats);
        let order: Vec<Seat> = Seat::ALL[1..seats].to_vec();
        for (i, &player) in order.iter().enumerate() {
            g.concede(player);
            let last = i + 1 == order.len();
            if !last {
                assert_eq!(g.s.outcome(), None, "{seats} seats, after {player:?}");
                assert_eq!(g.s.players().count() as usize, seats - i - 1);
            }
        }
        assert_eq!(g.s.outcome(), Some(Outcome::Win(Seat::P0)), "{seats} seats");
    }
}

/// CR 104.4a: "If all the players remaining in a game lose simultaneously, the game is a draw."
/// After one player has left, the two still in the game lose at once.
#[test]
fn everyone_left_losing_at_once_is_a_draw() {
    let mut g = pod(3);
    g.concede(Seat::P1);
    assert_eq!(g.s.outcome(), None);
    g.s.board().set_life(Seat::P0, 0);
    g.s.board().set_life(Seat::P2, 0);
    let ended = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(matches!(ended, Step::Over(_)), "{ended:?}");
    assert_eq!(g.s.outcome(), Some(Outcome::Draw));
}

/// A game of two ends the moment one player loses, and nobody leaves it.
#[test]
fn a_game_of_two_ends_when_one_player_concedes() {
    let mut g = pod(2);
    g.concede(Seat::P1);
    assert_eq!(g.s.outcome(), Some(Outcome::Win(Seat::P0)));
    assert!(!g.left_game(Seat::P1));
    assert_eq!(g.s.players().count(), 2);
}
