//! A copy effect's "except it has changeling" makes the copy every creature type: changeling
//! is a characteristic-defining ability ([CR 702.73a]) that becomes part of the copiable values
//! ([CR 707.9a]). Omni-Changeling is such a card.
//!
//! [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
//! [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a

use vellum_card::effect::build::{create_copy_except, target, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, CopyChange, CopyException, Cost, CounterKind, ExceptIx, Face,
    Filter, Keywords, ObjectAbility, Players, Replacement, Supertypes, TargetSpec, Types,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

static MIMIC: CardDef = vellum_card::definition::card(
    "Test Mimic",
    &[Face {
        types: Types::ARTIFACT,
        excepts: &[CopyException(&[CopyChange::AddKeywords(
            Keywords::CHANGELING,
        )])],
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

#[test]
fn a_copy_that_gains_changeling_is_every_creature_type() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &MIMIC]);
    let mut g = Game::with(
        &CARDS,
        &[(30, "Test Land"), (5, "Test Bear"), (1, "Test Mimic")],
        Profile::EXACT,
    );
    let mimic = g.give(g.me, MIMIC.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: mimic,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    if g.decide().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    g.pass_both();
    let token =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.object(slot).is_token())
            .expect("a token copy");
    assert!(g.s.derived(token).subtypes.every_creature_type());
    assert!(!g.s.derived(bear).subtypes.every_creature_type());
}

/// A 0/0 that may enter as a copy of a permanent you control, legendary and snow, and as a
/// creature with two +1/+1 counters and changeling.
static FROST_MIMIC: CardDef = vellum_card::definition::card(
    "Test Frost Mimic",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        has_mana_cost: true,
        excepts: &[
            CopyException(&[
                CopyChange::WithSupertypes(Supertypes::LEGENDARY.union(Supertypes::SNOW)),
                CopyChange::IfCreature {
                    except: ExceptIx::new(1),
                    counter: CounterKind::PlusOne,
                    count: 2,
                },
            ]),
            CopyException(&[CopyChange::AddKeywords(Keywords::CHANGELING)]),
        ],
        abilities: &[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Whose(&Players::You),
            Some(ExceptIx::new(0)),
        ))],
        ..Face::EMPTY
    }],
);

static TRINKET: CardDef = vellum_card::definition::card(
    "Test Trinket",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// What the copy would be decides what a creature's exception gives it (see CR 614.12): a copy
/// of a creature has the counters and changeling, and a copy of an artifact neither.
#[test]
fn only_a_copy_that_is_a_creature_has_the_creature_exception() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &TRINKET, &FROST_MIMIC]);
    for creature in [true, false] {
        let mut g = Game::with(
            &CARDS,
            &[
                (30, "Test Land"),
                (5, "Test Bear"),
                (1, "Test Trinket"),
                (1, "Test Frost Mimic"),
            ],
            Profile::EXACT,
        );
        let original = if creature { BEAR.name } else { TRINKET.name };
        let original = g.give(g.me, original, Zone::Battlefield);
        let mimic = g.give(g.me, FROST_MIMIC.name, Zone::Hand);
        g.pick(cast(mimic));
        g.pass_both();
        g.pick(Opt::Object(original));
        let _ = g.current();

        let copy = *g.s.derived(mimic);
        assert!(copy.supertypes.contains(Supertypes::LEGENDARY));
        assert!(copy.supertypes.contains(Supertypes::SNOW));
        assert_eq!(copy.subtypes.every_creature_type(), creature);
        assert_eq!(
            g.s.counters_of(mimic, CounterKind::PlusOne),
            if creature { 2 } else { 0 }
        );
    }
}
