//! Neighbouring values of instructions that add an amount of mana.

use vellum_card::Effect;

use super::{Kind, amounts};

/// Each neighbour of a mana instruction that adds a different amount, everything else kept.
pub(super) fn amount(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::AddManaOfKind {
            player,
            kind,
            amount,
        } => {
            for (name, amount) in amounts(amount) {
                let changed = Effect::AddManaOfKind {
                    player,
                    kind,
                    amount,
                };
                add(Kind::Amount, name, changed);
            }
        }
        Effect::AddManaUntilEndOfCombat {
            player,
            color,
            amount,
        } => {
            for (name, amount) in amounts(amount) {
                let changed = Effect::AddManaUntilEndOfCombat {
                    player,
                    color,
                    amount,
                };
                add(Kind::Amount, name, changed);
            }
        }
        Effect::AddManaOfOneColor { player, amount } => {
            for (name, amount) in amounts(amount) {
                add(
                    Kind::Amount,
                    name,
                    Effect::AddManaOfOneColor { player, amount },
                );
            }
        }
        Effect::AddManaInAnyCombination { player, amount } => {
            for (name, amount) in amounts(amount) {
                let changed = Effect::AddManaInAnyCombination { player, amount };
                add(Kind::Amount, name, changed);
            }
        }
        _ => {}
    }
}
