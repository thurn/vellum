//! Token copies of several permanents that one instruction creates together, attached to what
//! the originals are attached to, and permanents that enter as a copy for a time or in a form
//! they choose, with test-only cards.
//!
//! Implements: none. Exercises CR 303.4i, CR 301.5e, CR 614.5, CR 707.2 and CR 707.5.

use vellum_card::prelude::*;
use vellum_card::{Arrival, Replacement, SpecIx, Subject};

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::{next_turn, settle};
use crate::facade::card::{FaceIx, Purpose};
use crate::facade::ids::Slot;
use crate::facade::state::TurnStep;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const PUMP: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::ModifyPt(1, 1)],
};

/// A 2/2 creature.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

/// An Equipment: "Equipped creature gets +1/+1."
static BLADE: CardDef = card(
    "Test Blade",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[Ability::static_ability(&PUMP)])],
);

/// An Equipment Cat creature with reconfigure: "Equipped creature gets +1/+1."
static CAT: CardDef = card(
    "Test Cat",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .subtypes(Subtypes::of(&[Subtype::Equipment, Subtype::Cat]))
        .power_toughness(1, 1)
        .abilities(&[
            Ability::static_ability(&PUMP),
            Ability::reconfigure_attach(mana("{0}")),
            Ability::reconfigure_unattach(mana("{0}")),
        ])],
);

/// An Aura: "Enchant creature. Enchanted creature gets +1/+1."
static BLESSING: CardDef = card(
    "Test Blessing",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().targeting(&[TargetSpec::permanent(creature())]),
            Ability::static_ability(&PUMP),
        ])],
);

/// An Aura: "Enchant creature an opponent controls".
static CURSE: CardDef = card(
    "Test Curse",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().targeting(&[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))]),
        ])],
);

const SATYR_FACE: Face = Face::EMPTY
    .cost(mana("{1}"))
    .types(Types::CREATURE)
    .power_toughness(2, 2)
    .casting(&[CastingOption::Bestow(mana("{0}"))])
    .abilities(&[Ability::static_ability(&PUMP)]);

/// A 2/2 with bestow {0}: "Enchanted creature gets +1/+1."
static SATYR: CardDef = card("Test Satyr", &[SATYR_FACE, SATYR_FACE.bestowed()]);

/// "If you would create one or more tokens, you create that many plus one instead."
static EXTRA: CardDef = card(
    "Test Extra",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Plus(1),
        ))])],
);

/// "Whenever you create one or more tokens, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::creates_tokens(Players::You, Filter::Any))
                .effect(&gain_life(you(), 1)),
        ])],
);

/// "For each nontoken permanent attached to target creature, create a token that's a copy of that
/// permanent attached to that creature." For free.
static COPY_ATTACHED: CardDef = card(
    "Test Copy Attached",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(creature())])
            .effect(&create_copies_arriving(
                you(),
                permanents(Filter::All(&[
                    nontoken(),
                    Filter::AttachedTo(&Objects::Target(SpecIx::new(0))),
                ])),
                Amount::Fixed(1),
                None,
                &Arrival::attached_to(&Objects::Target(SpecIx::new(0))),
            ))])],
);

/// "Whenever a creature you control attacks, for each nontoken permanent attached to it, create a
/// token that's a copy of that permanent attached to that creature."
static CAPTAIN: CardDef = card(
    "Test Captain",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
        ))
        .effect(&create_copies_arriving(
            you(),
            permanents(Filter::All(&[
                nontoken(),
                Filter::AttachedTo(&Objects::TriggeredOn),
            ])),
            Amount::Fixed(1),
            None,
            &Arrival::attached_to(&Objects::TriggeredOn),
        ))])],
);

/// "Destroy target creature." For free.
static KILL: CardDef = card(
    "Test Kill",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(creature())])
            .effect(&destroy(target()))])],
);

/// "Create a token that's a copy of target permanent." For free.
static COPY_ONE: CardDef = card(
    "Test Copy One",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Any)])
            .effect(&create_copy(you(), target()))])],
);

/// "As this artifact enters, you may have it become a copy of any creature on the battlefield
/// until end of turn, except it has haste."
static MIRROR: CardDef = card(
    "Test Mirror",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ARTIFACT)
        .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
        .abilities(&[Ability::replacing(&Replacement::become_copy_as_enters(
            &creature(),
            Some(ExceptIx::new(0)),
            Duration::EndOfTurn,
        ))])],
);

/// "As this creature enters, it becomes your choice of a 3/3 creature with flying or a 0/12
/// creature with defender."
static SHIFTER: CardDef = card(
    "Test Shifter",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .excepts(&[
            CopyException(&[
                CopyChange::PowerToughness(3, 3),
                CopyChange::AddKeywords(Keywords::FLYING),
            ]),
            CopyException(&[
                CopyChange::PowerToughness(0, 12),
                CopyChange::AddKeywords(Keywords::DEFENDER),
            ]),
        ])
        .abilities(&[Ability::replacing(&Replacement::enters_as_form(&[
            ExceptIx::new(0),
            ExceptIx::new(1),
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &BLADE,
    &CAT,
    &BLESSING,
    &CURSE,
    &SATYR,
    &EXTRA,
    &WATCHER,
    &COPY_ATTACHED,
    &COPY_ONE,
    &CAPTAIN,
    &KILL,
    &MIRROR,
    &SHIFTER,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, BEAR.name),
    (2, BLADE.name),
    (2, CAT.name),
    (2, BLESSING.name),
    (2, CURSE.name),
    (2, SATYR.name),
    (1, EXTRA.name),
    (1, WATCHER.name),
    (2, COPY_ATTACHED.name),
    (2, COPY_ONE.name),
    (1, CAPTAIN.name),
    (1, KILL.name),
    (2, MIRROR.name),
    (2, SHIFTER.name),
];

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    (g, bear)
}

/// Puts the card named `name` onto the battlefield under my control attached to `host`.
fn attached(g: &mut Game, name: &str, host: Slot) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    let (gear, host) = (g.s.permanent_at(slot), g.s.permanent_at(host));
    g.s.attach(gear.unwrap(), host.unwrap());
    slot
}

/// Casts the free sorcery named `name` on `target` and resolves it.
fn copies(g: &mut Game, name: &str, target: Slot) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if !g.is_paused() && g.current().kind == DecisionKind::Target {
        g.pick_object(target);
    }
    g.pass_both();
}

/// The tokens on the battlefield named `name`.
fn tokens(g: &Game, name: &str) -> Vec<Slot> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.object(slot).is_token() && g.s.definition_name(&g.t, slot) == name)
        .collect()
}

fn size(g: &mut Game, slot: Slot) -> (i64, i64) {
    use vellum_kernel::Number as _;
    g.current();
    let d = g.s.derived(slot);
    (d.power.to_i64(), d.toughness.to_i64())
}

fn has(g: &mut Game, slot: Slot, keyword: Keywords) -> bool {
    g.current();
    g.s.derived(slot).keywords.contains(keyword)
}

/// The copies of two permanents enter in one event, so "one or more tokens" triggers once.
#[test]
fn copies_of_several_attachments_enter_attached_as_one_event() {
    let (mut g, bear) = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    attached(&mut g, BLADE.name, bear);
    attached(&mut g, BLESSING.name, bear);
    assert_eq!(size(&mut g, bear), (4, 4));
    copies(&mut g, COPY_ATTACHED.name, bear);
    settle(&mut g);
    for name in [BLADE.name, BLESSING.name] {
        let made = tokens(&g, name);
        assert_eq!(made.len(), 1, "{name}");
        assert_eq!(g.s.object(made[0]).attached_to(), Some(bear), "{name}");
    }
    assert_eq!(size(&mut g, bear), (6, 6));
    assert_eq!(g.s.player(g.me).life(), 21);
}

/// One token more than the instruction would create, whichever it copies: a copy of the first.
#[test]
fn an_extra_token_is_added_once_to_all_the_copies() {
    let (mut g, bear) = game();
    g.give(g.me, EXTRA.name, Zone::Battlefield);
    attached(&mut g, BLADE.name, bear);
    attached(&mut g, BLESSING.name, bear);
    copies(&mut g, COPY_ATTACHED.name, bear);
    assert_eq!(tokens(&g, BLADE.name).len(), 2);
    assert_eq!(tokens(&g, BLESSING.name).len(), 1);
    assert_eq!(size(&mut g, bear), (7, 7));
}

/// The opponent's Aura enchants a creature of an opponent of theirs. My copy of it would enchant
/// my own creature, which it can't, so it isn't created (CR 303.4i).
#[test]
fn a_copy_of_an_aura_that_cant_enchant_the_creature_isnt_created() {
    let (mut g, bear) = game();
    let curse = g.give(g.them, CURSE.name, Zone::Battlefield);
    if g.s.object(curse).attached_to().is_none() {
        let (aura, host) = (g.s.permanent_at(curse), g.s.permanent_at(bear));
        g.s.attach(aura.unwrap(), host.unwrap());
    }
    attached(&mut g, BLADE.name, bear);
    copies(&mut g, COPY_ATTACHED.name, bear);
    assert!(tokens(&g, CURSE.name).is_empty());
    assert_eq!(tokens(&g, BLADE.name).len(), 1);
    assert_eq!(g.s.object(curse).attached_to(), Some(bear));
}

/// Attaching an Equipment with reconfigure stops it being a creature (CR 702.151b), so a token
/// that enters attached is none until it becomes unattached.
#[test]
fn a_copy_of_a_reconfigured_equipment_enters_attached_and_is_no_creature() {
    let (mut g, bear) = game();
    let cat = g.give(g.me, CAT.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: cat,
        ability: crate::facade::card::ObjectAbility::own(1),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    g.pass_both();
    copies(&mut g, COPY_ATTACHED.name, bear);
    let made = tokens(&g, CAT.name);
    assert_eq!(made.len(), 1);
    assert_eq!(size(&mut g, bear), (4, 4));
    assert_eq!(g.s.object(made[0]).attached_to(), Some(bear));
    assert!(!g.s.derived(made[0]).types.contains(Types::CREATURE));
    let token = g.s.permanent_at(made[0]).unwrap();
    g.s.unattach(token);
    g.s.end_while_attached(token);
    assert_eq!(size(&mut g, made[0]), (1, 1));
    assert!(g.s.derived(made[0]).types.contains(Types::CREATURE));
}

/// The Blade and the Blessing were attached to the attacker as it last existed (see
/// [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)), and their copies have nothing
/// to be attached to: the Blade's enters unattached (CR 301.5e) and the Blessing's isn't created
/// (CR 303.4i). `XMage` and Forge both copy nothing once the attacker has left.
#[test]
fn copies_of_what_was_attached_to_an_attacker_that_died_enter_unattached() {
    let (mut g, bear) = game();
    g.give(g.me, CAPTAIN.name, Zone::Battlefield);
    let blade = attached(&mut g, BLADE.name, bear);
    attached(&mut g, BLESSING.name, bear);
    let kill = g.give(g.me, KILL.name, Zone::Hand);
    g.at(g.me, TurnStep::BeginningOfCombat);
    while g.decide().kind != DecisionKind::Attacker {
        g.choose(Choice(0));
    }
    g.pick(Opt::attack(bear));
    while g.decide().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.stack().len(), 1);
    g.pick(cast(kill));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    settle(&mut g);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(blade).attached_to(), None);
    let made = tokens(&g, BLADE.name);
    assert_eq!(made.len(), 1);
    assert_eq!(g.s.object(made[0]).attached_to(), None);
    assert!(tokens(&g, BLESSING.name).is_empty());
}

/// Being bestowed is no copiable value (CR 702.103b, CR 707.2), so the token is the creature.
#[test]
fn a_copy_of_a_bestowed_aura_is_a_creature_attached_to_nothing() {
    let (mut g, bear) = game();
    let satyr = g.give(g.me, SATYR.name, Zone::Hand);
    g.pick(Opt::Cast {
        slot: satyr,
        face: FaceIx::BESTOWED,
        costs: crate::facade::card::Castings::only(0),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    g.pass_both();
    assert_eq!(g.s.object(satyr).attached_to(), Some(bear));
    copies(&mut g, COPY_ATTACHED.name, bear);
    let made = tokens(&g, SATYR.name);
    assert_eq!(made.len(), 1);
    assert_eq!(g.s.object(made[0]).attached_to(), None);
    assert_eq!(size(&mut g, made[0]), (2, 2));
    assert!(g.s.derived(made[0]).types.contains(Types::CREATURE));
    assert_eq!(size(&mut g, bear), (3, 3));
}

/// A token that is a copy of the Mirror chooses as it enters, and is the Mirror again once the
/// turn ends. Its counters stay.
#[test]
fn a_token_that_enters_as_a_copy_until_end_of_turn_is_itself_again() {
    let (mut g, bear) = game();
    let mirror = g.give(g.me, MIRROR.name, Zone::Battlefield);
    copies(&mut g, COPY_ONE.name, mirror);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::EnterAsCopy, "{d:?}");
    g.pick(Opt::Object(bear));
    let made = tokens(&g, BEAR.name);
    assert_eq!(made.len(), 1);
    assert_eq!(size(&mut g, made[0]), (2, 2));
    assert!(has(&mut g, made[0], Keywords::HASTE));
    let object = g.s.current(g.s.object_ref(made[0])).unwrap();
    let _ = (g.s.add_counters(object, CounterKind::PlusOne, 1, false)).unwrap();
    next_turn(&mut g);
    assert_eq!(tokens(&g, MIRROR.name), made);
    assert!(!g.s.derived(made[0]).types.contains(Types::CREATURE));
    assert_eq!(g.s.counters_of(made[0], CounterKind::PlusOne), 1);
}

/// A permanent that copies the Mirror while it is a creature copies that creature with haste, and
/// not how long the Mirror is one.
#[test]
fn a_copy_of_the_mirror_copies_the_creature_and_not_the_duration() {
    let (mut g, bear) = game();
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    g.pick(cast(mirror));
    g.pass_both();
    g.current();
    g.pick(Opt::Object(bear));
    copies(&mut g, COPY_ONE.name, mirror);
    let made = tokens(&g, BEAR.name);
    assert_eq!(made.len(), 1);
    next_turn(&mut g);
    assert_eq!(g.s.definition_name(&g.t, mirror), MIRROR.name);
    assert_eq!(size(&mut g, made[0]), (2, 2));
    assert!(has(&mut g, made[0], Keywords::HASTE));
}

/// A token copy of a creature in a form chooses a form of its own and has the keywords of both
/// (CR 707.2, CR 707.5). In another zone the card is a 0/0 with neither.
#[test]
fn a_token_copy_of_a_form_chooses_again() {
    let (mut g, _) = game();
    let shifter = g.give(g.me, SHIFTER.name, Zone::Hand);
    g.pick(cast(shifter));
    g.pass_both();
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::Form, 2), "{d:?}");
    g.pick(Opt::Number(1));
    assert_eq!(size(&mut g, shifter), (0, 12));
    copies(&mut g, COPY_ONE.name, shifter);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Form, "{d:?}");
    // The token isn't on the battlefield yet, so the question shows the creature it copies.
    assert_eq!(d.about.sole(), Some(shifter));
    g.pick(Opt::Number(0));
    let made = tokens(&g, SHIFTER.name);
    assert_eq!(size(&mut g, made[0]), (3, 3));
    assert!(has(
        &mut g,
        made[0],
        Keywords::FLYING.union(Keywords::DEFENDER)
    ));
    assert!(!has(&mut g, shifter, Keywords::FLYING));
    let held = g.give(g.me, SHIFTER.name, Zone::Hand);
    assert_eq!(i64::from(g.s.power(&g.t, held)), 0);
}
