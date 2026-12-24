//! "Whenever this Equipment becomes attached to a creature" (`TriggerEvent::BecomesAttached`, see
//! CR 603.2e) and "for as long as this Equipment remains attached to it"
//! (`Duration::WhileAttachedToIt`, see CR 611.2b), shown with a test Equipment that makes its
//! creature a copy of an opponent's.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

/// "Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains
/// attached to it, that creature becomes a copy of a creature an opponent controls." and
/// "Equip {0}".
static MASK: CardDef = card(
    "Test Mask",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))
        .abilities(&[
            Ability::triggered(&Trigger::becomes_attached(
                vellum_card::Subject::This,
                &creature(),
            ))
            .effect(&become_copy(
                Objects::TriggeredOn,
                permanents(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                Duration::WhileAttachedToIt(&Objects::This),
            )),
            Ability::equip(mana("{0}")),
        ])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static GIANT: CardDef = card(
    "Test Giant",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(5, 5)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &MASK, &BEAR, &GIANT]);

/// Equips `host` with `mask`, and resolves that and what it triggers.
fn equip(g: &mut Game, mask: Slot, host: Slot) {
    g.pick(Opt::Activate {
        slot: mask,
        ability: ObjectAbility::own(1),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(host);
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
        g.decide();
    }
}

/// The copy begins as the Equipment becomes attached, ends for good as it moves to another
/// creature, and begins on that one. Attaching it to the creature it is on does nothing
/// ([CR 701.3b]), so the copy goes on.
///
/// [CR 701.3b]: https://yawgatog.com/resources/magic-rules/#R7013b
#[test]
fn a_copy_lasts_while_the_equipment_stays_on_its_creature() {
    let mut g = Game::with(
        &CARDS,
        &[
            (14, LAND.name),
            (2, MASK.name),
            (2, BEAR.name),
            (2, GIANT.name),
        ],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    g.main(me);
    let mask = g.give(me, MASK.name, Zone::Battlefield);
    let [first, second] = [(); 2].map(|()| g.give(me, BEAR.name, Zone::Battlefield));
    let _giant = g.give(them, GIANT.name, Zone::Battlefield);
    g.decide();
    let powers = |g: &Game| [first, second].map(|slot| g.s.power(&g.t, slot));

    equip(&mut g, mask, first);
    assert_eq!(powers(&g), [5, 2]);
    equip(&mut g, mask, first);
    assert_eq!(powers(&g), [5, 2]);
    equip(&mut g, mask, second);
    assert_eq!(powers(&g), [2, 5]);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}
