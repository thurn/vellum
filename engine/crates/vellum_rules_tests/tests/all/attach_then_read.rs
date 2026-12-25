//! An instruction that reads a creature's power right after one that attached an Equipment to it,
//! or unattached one from it (see CR 613.1), shown with a test Equipment that does each and then
//! has its controller gain life equal to that power.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

const POWER_AS_LIFE: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::Power(target()),
};

/// "Equipped creature gets +1/+0.", "{0}: Attach this Equipment to target creature. You gain life
/// equal to its power." and "{0}: Unattach this Equipment. You gain life equal to target
/// creature's power."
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
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
            Ability::activated(Cost::mana(mana("{0}")))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[attach(this(), target()), POWER_AS_LIFE])),
            Ability::activated(Cost::mana(mana("{0}")))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[Effect::Unattach(this()), POWER_AS_LIFE])),
        ])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BLADE, &BEAR]);

/// Activates the `ability`th ability of `blade` on `creature` and resolves it.
fn activate(g: &mut Game, blade: Slot, ability: u8, creature: Slot) {
    g.pick(Opt::Activate {
        slot: blade,
        ability: ObjectAbility::own(ability),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(creature);
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
        g.decide();
    }
}

#[test]
fn an_instruction_after_an_attach_or_an_unattach_reads_the_new_power() {
    let mut g = Game::with(
        &CARDS,
        &[(14, LAND.name), (2, BLADE.name), (2, BEAR.name)],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    let blade = g.give(me, BLADE.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    g.decide();
    let life = |g: &Game| g.s.player(me).life();
    let start = life(&g);

    activate(&mut g, blade, 1, bear);
    assert_eq!(life(&g), start + 3);
    activate(&mut g, blade, 2, bear);
    assert_eq!(life(&g), start + 5);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}
