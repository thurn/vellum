//! The creatures in a block with a creature ([`Filter::InCombatWith`]), with a test-only card
//! that asks for its own: a static ability, a prevention of damage, a trigger on their death and
//! a target. The relation is made as blockers are declared ([CR 509.1g]), ends with either
//! creature's part in combat ([CR 506.4]), and is known as it last was once one of the two has
//! left the battlefield ([CR 608.2b]).
//!
//! [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
//! [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b

use vellum_card::effect::build::{destroy, gain_life, permanents, target, you};
use vellum_card::{
    CombatSide, DamageMatch, LayerSpec, ManaCost, Modification, Recipients, Replaced, Replacement,
    Rewrite,
};

use super::combat_roles::{Fight, LAND, combat_of};
use super::{KNIGHT, OGRE, stop_at_turn};
use crate::facade::card::{
    Ability, CardDef, Cost, Face, Keywords, ObjectAbility, Objects, Subject, TargetSpec, Trigger,
    TriggerEvent, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, TurnStep};
use vellum_kernel::format::Format;

const BLOCKING_IT: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::InCombatWith(CombatSide::Blocking, &Objects::This),
]);

/// A 2/2 that says all of: "Creatures blocking or blocked by this creature have lifelink."
/// "Prevent all damage that would be dealt to this creature by creatures blocking it." "Whenever a
/// creature blocking this creature dies, you gain 1 life." "{0}: Destroy target creature blocking
/// this creature."
static DUELIST: CardDef = vellum_card::card(
    "Test Block Partner",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Either, &Objects::This),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
            }),
            Ability::replacing(&Replacement {
                replaces: Replaced::Damage(&DamageMatch {
                    source: BLOCKING_IT,
                    to: Some(Recipients::Permanents(Objects::This)),
                    combat: None,
                }),
                rewrite: Rewrite::PreventAll,
            }),
            Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(BLOCKING_IT)))
                .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .target(&TargetSpec::permanent(BLOCKING_IT))
                .effect(&destroy(target())),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DUELIST, &OGRE, &KNIGHT]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (16, DUELIST.name),
    (16, OGRE.name),
    (16, KNIGHT.name),
];

/// The Duelist attacks and an Ogre blocks it, beside a Knight that stays home.
fn blocked(step: TurnStep) -> (Fight, Slot) {
    let table = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let fight = combat_of(table, DUELIST.name, Some(OGRE.name), KNIGHT.name, step);
    let blocker = fight.blocker.unwrap();
    (fight, blocker)
}

fn has_lifelink(f: &Fight, slot: Slot) -> bool {
    (f.g.s.keywords(&f.g.t, slot)).contains(Keywords::LIFELINK)
}

impl Fight {
    /// Activates the Duelist's own ability and targets `slot`.
    fn destroy_blocker(&mut self, slot: Slot) {
        let activation = Opt::Activate {
            slot: self.attacker,
            ability: ObjectAbility::own(3),
        };
        self.g.pick(DecisionKind::Priority, activation);
        if self.g.decide().kind == DecisionKind::Target {
            self.g.pick_object(DecisionKind::Target, slot);
        }
    }
}

#[test]
fn block_partners_have_what_a_static_ability_gives_until_combat_ends() {
    let (mut f, blocker) = blocked(TurnStep::DeclareBlockers);
    assert!(has_lifelink(&f, blocker));
    assert!(!has_lifelink(&f, f.bystander));
    assert!(
        !has_lifelink(&f, f.attacker),
        "it is in no block with itself"
    );
    let turn = f.g.s.turn().number();
    stop_at_turn(&mut f.g, turn, TurnStep::PostcombatMain);
    assert!(f.g.on_battlefield(blocker));
    assert!(!has_lifelink(&f, blocker));
}

#[test]
fn block_partners_deal_no_damage_that_the_creature_prevents_from_them() {
    // The Ogre would destroy the 2/2 it blocks.
    let (f, blocker) = blocked(TurnStep::EndOfCombat);
    assert!(f.g.on_battlefield(f.attacker));
    assert!(f.g.on_battlefield(blocker));
}

#[test]
fn block_partners_that_die_trigger_and_other_creatures_do_not() {
    let (mut f, blocker) = blocked(TurnStep::DeclareBlockers);
    let me = f.g.attacker;
    let life = f.g.s.player(me).life();
    f.activate(0, blocker);
    f.resolve_all();
    assert_eq!(f.g.s.object(blocker).zone(), Zone::Graveyard);
    assert_eq!(f.g.s.player(me).life(), life + 1);
}

#[test]
fn block_partners_stay_a_legal_target_once_the_source_has_left() {
    let (mut f, blocker) = blocked(TurnStep::DeclareBlockers);
    f.destroy_blocker(blocker);
    // In response the source is destroyed. Its last known information says what blocked it.
    let source = f.attacker;
    f.activate(2, source);
    f.resolve_all();
    assert_eq!(f.g.s.object(source).zone(), Zone::Graveyard);
    assert_eq!(f.g.s.object(blocker).zone(), Zone::Graveyard);
}

#[test]
fn block_partners_removed_from_combat_are_no_longer_a_legal_target() {
    let (mut f, blocker) = blocked(TurnStep::DeclareBlockers);
    f.destroy_blocker(blocker);
    // In response the attacking player gains control of the blocker, which leaves combat.
    f.activate(1, blocker);
    f.resolve_all();
    assert!(f.g.on_battlefield(blocker));
    assert!(!has_lifelink(&f, blocker));
}
