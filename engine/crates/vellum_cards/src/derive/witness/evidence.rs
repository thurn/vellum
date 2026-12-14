//! Witnesses for collecting evidence ([CR 701.59a]): player 0's graveyard holding cards of
//! total mana value exactly N, who may collect evidence N, and one short of N, who can't
//! ([CR 701.59b]). A wrong N, or a payment that counts cards rather than their mana values,
//! then changes what the player is offered.
//!
//! [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
//! [CR 701.59b]: https://yawgatog.com/resources/magic-rules/#R70159b

use std::cell::RefCell;

use vellum_card::CostPart;
use vellum_engine::card::{Behavior, CardDef, Effect};

use super::Witness;
use crate::names;

/// The largest N with witnesses. Printed cards collect evidence up to 10.
const MOST: usize = 10;

/// Cards of total mana value `n`, from the fewest cards.
const fn cards(n: usize) -> &'static [&'static str] {
    const ONE: &str = names::SAVANNAH_LIONS;
    const TWO: &str = names::GRIZZLY_BEARS;
    const THREE: &str = names::CENTAUR_COURSER;
    const SIX: &str = names::MAHAMOTI_DJINN;
    match n {
        0 => &[],
        1 => &[ONE],
        2 => &[TWO],
        3 => &[THREE],
        4 => &[THREE, ONE],
        5 => &[THREE, TWO],
        6 => &[SIX],
        7 => &[SIX, ONE],
        8 => &[SIX, TWO],
        9 => &[SIX, THREE],
        _ => &[SIX, THREE, ONE],
    }
}

const fn graveyard(words: &'static str, n: usize) -> Witness {
    Witness {
        words,
        mine: &[],
        theirs: &[],
        hand: &[],
        theirs_graveyard: &[],
        mine_graveyard: cards(n),
        mine_library: &[],
        prelude: &[],
    }
}

/// Player 0's graveyard at each total mana value, exactly the evidence and one short of it.
static EXACT: [Witness; MOST + 1] = {
    const fn at(n: usize) -> Witness {
        graveyard("with exactly the evidence it collects", n)
    }
    [
        at(0),
        at(1),
        at(2),
        at(3),
        at(4),
        at(5),
        at(6),
        at(7),
        at(8),
        at(9),
        at(10),
    ]
};
static SHORT: [Witness; MOST + 1] = {
    const fn at(n: usize) -> Witness {
        graveyard("with one mana value short of the evidence it collects", n)
    }
    [
        at(0),
        at(1),
        at(2),
        at(3),
        at(4),
        at(5),
        at(6),
        at(7),
        at(8),
        at(9),
        at(10),
    ]
};

/// Each N that `def` collects evidence of: in an ability's cost, an additional cost, a
/// casting option, or "you may collect evidence N" as an ability resolves.
fn amounts(def: &CardDef) -> Vec<u8> {
    let found = RefCell::new(Vec::new());
    let add = |parts: &[CostPart]| {
        found
            .borrow_mut()
            .extend(parts.iter().filter_map(CostPart::evidence));
    };
    for face in def.faces {
        add(face.additional_cost);
        face.casting.iter().for_each(|option| add(option.parts()));
        for ability in face.abilities.iter().chain(face.grants) {
            add(ability.cost().parts());
            if let Behavior::Data(effect) = ability.body() {
                effect.any(&|instruction| {
                    if let Effect::MayPay { cost, .. } = instruction {
                        add(cost.parts());
                    }
                    false
                });
            }
        }
    }
    found.into_inner()
}

/// The witnesses of each N that `def` collects evidence of, up to [`MOST`].
pub(super) fn evidence_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut out = Vec::new();
    for n in amounts(def).into_iter().map(usize::from) {
        if (1..=MOST).contains(&n) {
            out.extend([&EXACT[n], &SHORT[n - 1]]);
        }
    }
    out
}
