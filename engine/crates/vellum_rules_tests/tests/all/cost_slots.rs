//! A kicker whose cost is not mana ([CR 702.33a]), an equip ability that names a quality
//! ([CR 702.6c]) and "the top X cards" of a library read as an amount (see CR 608.2h), played
//! with test-only cards.
//!
//! [CR 702.33a]: https://yawgatog.com/resources/magic-rules/#R70233a
//! [CR 702.6c]: https://yawgatog.com/resources/magic-rules/#R7026c

use vellum_card::effect::build::{
    draw, exile, if_else, modify, target, top_of_library_amount, you,
};
use vellum_card::prelude::{
    Ability, Amount, CardDef, CastingKind, CastingOption, Condition, CostPart, Duration, Effect,
    Face, Filter, LayerSpec, ManaCost, Modification, Objects, Players, Subtype, Subtypes,
    TargetSpec, Trigger, Types, Zone as CardZone, card, mana,
};

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of};
use crate::facade::card::{Castings, FaceIx, ObjectAbility, Purpose};
use crate::facade::ids::Slot;
use crate::facade::state::{Continuous, Duration as Lasting, LayerChange, StackItem, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

static SACRIFICE_CREATURE: [CostPart; 1] = [CostPart::sacrifice(Filter::Types(Types::CREATURE))];

/// {1} Instant. "Kicker—Sacrifice a creature." "Target creature gets -2/-2 until end of turn.
/// If this spell was kicked, that creature gets -5/-5 until end of turn instead." Vicious
/// Offering's text at a cost the test lands pay.
static OFFERING: CardDef = card(
    "Test Offering",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .casting(&[CastingOption::Kicker {
            cost: ManaCost::NONE,
            min_x: 0,
            parts: &SACRIFICE_CREATURE,
        }])
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&if_else(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-5, -5)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-2, -2)],
                    Duration::EndOfTurn,
                ),
            ))])],
);

/// {1} Sorcery. "Kicker {1}" "Draw a card. If this spell was kicked, draw two cards instead."
static MANA_KICKED: CardDef = card(
    "Test Mana Kicker",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::SORCERY)
        .casting(&[CastingOption::Kicker {
            cost: ManaCost::generic(1),
            min_x: 0,
            parts: &[],
        }])
        .abilities(&[Ability::spell().effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &draw(you(), 2),
            &draw(you(), 1),
        ))])],
);

/// {1} Instant. "Copy target instant or sorcery spell."
static TWIN: CardDef = card(
    "Test Twin",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().targeting(&[TargetSpec::spell()]).effect(
            &Effect::CopySpell {
                spells: Objects::Target(vellum_card::SpecIx::new(0)),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            },
        )])],
);

/// A 2/1 creature: "When this creature dies, draw a card."
static MARTYR: CardDef = card(
    "Test Martyr",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 1)
        .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])],
);

/// A 6/6 creature, which -5/-5 leaves a 1/1 and -2/-2 a 4/4.
static GIANT: CardDef = card(
    "Test Giant",
    &[Face::EMPTY
        .cost(mana("{6}"))
        .types(Types::CREATURE)
        .power_toughness(6, 6)],
);

/// A 1/1 Human creature.
static HUMAN: CardDef = card(
    "Test Human",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Human]))
        .power_toughness(1, 1)],
);

/// A 2/2 Human creature, another card than the 1/1, so that the two are two choices.
static HUMAN_KNIGHT: CardDef = card(
    "Test Human Knight",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Human, Subtype::Knight]))
        .power_toughness(2, 2)],
);

/// "Equip Human": a Human you control.
static HUMAN_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Human),
]))];

/// An Equipment: "Equipped creature gets +1/+1." "Equip Human {1}" "Equip {3}", as Dúnedain
/// Blade's first line and an equip ability with no quality.
static BLADE: CardDef = card(
    "Test Blade",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::equip_quality(&HUMAN_YOU_CONTROL, mana("{1}")),
            Ability::equip(mana("{3}")),
        ])],
);

/// "The number of creatures you control".
const CREATURES: Amount = Amount::Count(&Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
});

/// {0} Sorcery. "Exile the top X cards of your library, where X is the number of creatures
/// you control."
static DIG: CardDef = card(
    "Test Dig",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&exile(top_of_library_amount(&you(), &CREATURES)))])],
);

/// "One plus the mana value of the sacrificed artifact".
const ONE_PLUS_SACRIFICED: Amount = Amount::Plus(
    1,
    &Amount::ManaValue(Objects::Paid(vellum_card::CostAction::Sacrifice)),
);

/// Memorial Vault's ability on an artifact: "{T}, Sacrifice another artifact: Exile the top X
/// cards of your library, where X is one plus the mana value of the sacrificed artifact."
static VAULT: CardDef = card(
    "Test Vault",
    &[Face::EMPTY
        .cost(mana("{3}"))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(vellum_card::Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
        ]))
        .effect(&exile(top_of_library_amount(&you(), &ONE_PLUS_SACRIFICED)))])],
);

/// A {2} artifact with no abilities.
static ROCK: CardDef = card(
    "Test Rock",
    &[Face::EMPTY.cost(mana("{2}")).types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[
    &VAULT,
    &ROCK,
    &LAND,
    &BEAR,
    &OFFERING,
    &MANA_KICKED,
    &TWIN,
    &MARTYR,
    &GIANT,
    &HUMAN,
    &HUMAN_KNIGHT,
    &BLADE,
    &DIG,
]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (8, BEAR.name),
            (2, OFFERING.name),
            (2, MANA_KICKED.name),
            (2, TWIN.name),
            (2, MARTYR.name),
            (2, GIANT.name),
            (2, HUMAN.name),
            (2, HUMAN_KNIGHT.name),
            (2, BLADE.name),
            (2, DIG.name),
            (1, VAULT.name),
            (1, ROCK.name),
        ],
        Profile::EXACT,
    );
    for _ in 0..4 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

const KICKED: Castings = Castings::only(0);

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn activate(slot: Slot, i: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(i),
    }
}

fn pt(g: &mut Game, slot: Slot) -> (i64, i64) {
    use vellum_kernel::Number as _;
    g.current();
    let d = g.s.derived(slot);
    (d.power.to_i64(), d.toughness.to_i64())
}

fn hand(g: &Game) -> u32 {
    g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Hand))
        .count()
}

/// The objects the decision at hand offers.
fn offered(g: &mut Game) -> Vec<Slot> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .collect()
}

#[test]
fn a_kicker_that_sacrifices_is_offered_only_with_a_creature_to_sacrifice() {
    let mut g = game();
    let offering = g.give(g.me, OFFERING.name, Zone::Hand);
    // Its target is the opponent's creature: with none of the caster's own, there is nothing to
    // sacrifice, and the spell is cast unkicked.
    g.give(g.them, GIANT.name, Zone::Battlefield);
    let d = g.current();
    assert!(index_of(&d, cast(offering)).is_some());
    assert!(index_of(&d, cast_with(offering, KICKED)).is_none());
}

#[test]
fn kicking_sacrifices_while_casting_and_the_kicked_spell_gives_minus_five() {
    let mut g = game();
    let martyr = g.give(g.me, MARTYR.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let offering = g.give(g.me, OFFERING.name, Zone::Hand);
    g.pick(cast_with(offering, KICKED));
    // The only creature of the caster's is the one to sacrifice; the target is chosen first.
    if g.current().kind == DecisionKind::Target {
        g.pick_object(giant);
    }
    if g.current().kind == DecisionKind::ChooseObject {
        assert_eq!(g.current().prompt.purpose, Purpose::Sacrifice);
        g.pick_object(martyr);
    }
    // Paid as the spell was cast, before it resolves: the dies trigger goes on the stack
    // above it.
    assert_eq!(g.s.object(martyr).zone(), Zone::Graveyard);
    assert_eq!(g.s.stack().len(), 2, "the spell and the dies trigger");
    assert!(matches!(g.s.stack()[0].item, StackItem::Spell { .. }));
    assert!(matches!(g.s.stack()[1].item, StackItem::Triggered { .. }));
    let before = hand(&g);
    g.pass_both();
    assert_eq!(hand(&g), before + 1, "the trigger resolved first");
    g.pass_both();
    assert_eq!(pt(&mut g, giant), (1, 1));
}

#[test]
fn an_unkicked_offering_gives_minus_two() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let offering = g.give(g.me, OFFERING.name, Zone::Hand);
    g.pick(cast(offering));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(giant);
    }
    g.pass_both();
    assert_eq!(pt(&mut g, giant), (4, 4));
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
}

#[test]
fn a_copy_of_a_kicked_spell_is_kicked() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let offering = g.give(g.me, OFFERING.name, Zone::Hand);
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    g.pick(cast_with(offering, KICKED));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(giant);
    }
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(bear);
    }
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    // CR 707.10: the copy copies the decision to pay the kicker. It resolves before the
    // original, and gives the 6/6 -5/-5, where an unkicked copy would give -2/-2.
    g.pick(cast(twin));
    while g.s.stack().len() > 1 {
        g.pass_both();
    }
    assert_eq!(pt(&mut g, giant), (1, 1));
}

#[test]
fn a_mana_kicker_still_draws_two_when_kicked() {
    let mut g = game();
    let kicked = g.give(g.me, MANA_KICKED.name, Zone::Hand);
    let before = hand(&g);
    g.pick(cast_with(kicked, KICKED));
    g.pass_both();
    assert_eq!(hand(&g), before - 1 + 2);
}

#[test]
fn equip_human_offers_only_humans_you_control() {
    let mut g = game();
    let blade = g.give(g.me, BLADE.name, Zone::Battlefield);
    let first = g.give(g.me, HUMAN.name, Zone::Battlefield);
    let second = g.give(g.me, HUMAN_KNIGHT.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(g.them, HUMAN.name, Zone::Battlefield);
    g.pick(activate(blade, 1));
    assert_eq!(g.current().kind, DecisionKind::Target);
    let mut targets = offered(&mut g);
    targets.sort_unstable();
    let mut humans = vec![first, second];
    humans.sort_unstable();
    assert_eq!(targets, humans, "not {bear} or {theirs}");
}

#[test]
fn equip_with_no_quality_on_the_same_card_offers_any_creature_you_control() {
    let mut g = game();
    let blade = g.give(g.me, BLADE.name, Zone::Battlefield);
    let human = g.give(g.me, HUMAN.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.them, HUMAN.name, Zone::Battlefield);
    g.pick(activate(blade, 2));
    assert_eq!(g.current().kind, DecisionKind::Target);
    let mut targets = offered(&mut g);
    targets.sort_unstable();
    let mut mine = vec![human, bear];
    mine.sort_unstable();
    assert_eq!(targets, mine);
}

#[test]
fn equipment_stays_on_a_creature_that_stops_being_a_human() {
    let mut g = game();
    let blade = g.give(g.me, BLADE.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    // The bear is a Human until end of turn.
    let permanent = g.s.permanent_at(bear).unwrap();
    let source = g.s.card_really_is(bear);
    g.s.start_effect(
        source,
        Continuous::Layer(permanent, LayerChange::AddSubtype(Subtype::Human)),
        Lasting::EndOfTurn,
    )
    .unwrap();
    g.pick(activate(blade, 1));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    g.pass_both();
    assert_eq!(g.s.object(blade).attached_to(), Some(bear));
    // CR 702.6c: "Additional restrictions for an equip ability don't restrict what the
    // Equipment may be attached to."
    g.s.expire(Lasting::EndOfTurn);
    assert_eq!(pt(&mut g, bear), (3, 3));
    assert_eq!(g.s.object(blade).attached_to(), Some(bear));
}

/// Casts the test dig with `creatures` creatures of its caster's and returns how many cards
/// left the library, and how many it had.
fn dig_with(creatures: usize, library: Option<usize>) -> (usize, usize) {
    let mut g = game();
    for _ in 0..creatures {
        g.give(g.me, BEAR.name, Zone::Battlefield);
    }
    let dig = g.give(g.me, DIG.name, Zone::Hand);
    if let Some(keep) = library {
        while g.s.library(g.me).len() > keep {
            let top = g.s.library(g.me)[0];
            g.s.move_object(
                &mut crate::facade::replacement::event::Sink::off(),
                top,
                Zone::Graveyard,
                crate::facade::zone::Place::Top,
            )
            .unwrap();
        }
    }
    let before = g.s.library(g.me).len();
    g.pick(cast(dig));
    g.pass_both();
    (before - g.s.library(g.me).len(), before)
}

#[test]
fn library_top_of_zero_exiles_nothing() {
    assert_eq!(dig_with(0, None).0, 0);
}

#[test]
fn library_top_reads_its_amount_as_it_applies() {
    assert_eq!(dig_with(3, None).0, 3);
}

#[test]
fn library_top_larger_than_the_library_takes_the_whole_library() {
    let (exiled, had) = dig_with(4, Some(2));
    assert_eq!((exiled, had), (2, 2));
}

#[test]
fn library_top_reads_the_mana_value_of_a_sacrificed_artifact() {
    let mut g = game();
    let vault = g.give(g.me, VAULT.name, Zone::Battlefield);
    let rock = g.give(g.me, ROCK.name, Zone::Battlefield);
    let before = g.s.library(g.me).len();
    g.pick(activate(vault, 0));
    assert_eq!(g.s.object(rock).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(before - g.s.library(g.me).len(), 3);
}
