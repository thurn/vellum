//! A copy effect's "except it has changeling" makes the copy every creature type: changeling
//! is a characteristic-defining ability ([CR 702.73a]) that becomes part of the copiable values
//! ([CR 707.9a]). Omni-Changeling is such a card.
//!
//! [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
//! [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a

use vellum_card::effect::build::{create_copy_except, target, you};
use vellum_card::{
    Ability, AbilityIx, CardDef, CopyChange, CopyException, Cost, ExceptIx, Face, Keywords,
    ObjectAbility, TargetSpec, Types,
};

use super::LAND;
use super::cast::{BEAR, Game};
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
