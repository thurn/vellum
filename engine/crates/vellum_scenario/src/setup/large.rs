//! Cards whose games do not stay in Small.

use std::cell::Cell;
use vellum_card::{Filter, ManaGain, Node, Objects};

use vellum_engine::card::{Amount, Effect};
use vellum_engine::table::Capability;
use vellum_engine::{GameTable, LargeCardIx, REMEMBERED_MANA};

/// Whether one ability of a card of the game adds more restricted mana than Small's pool
/// holds, as "Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Spend this mana only to ..." does: the game
/// outgrows Small as it resolves.
pub(super) fn overfills_the_pool(table: &GameTable) -> bool {
    table.indices::<LargeCardIx>().any(|card| {
        let faces = table.def(card).faces;
        (faces
            .iter()
            .flat_map(|face| face.abilities.iter().chain(face.grants)))
        .any(|ability| {
            let added = Cell::new(0_usize);
            for effect in ability.data_effects() {
                effect.any(&|effect| {
                    if let Effect::Mana(
                        ManaGain::OfKind {
                            amount: Amount::Fixed(n),
                            spent_only: Some(_),
                            ..
                        }
                        | ManaGain::RestrictedCombination {
                            amount: Amount::Fixed(n),
                            ..
                        }
                        | ManaGain::KeptRestrictedCombination {
                            amount: Amount::Fixed(n),
                            ..
                        },
                    ) = effect
                    {
                        added.set(added.get() + usize::from(*n));
                    }
                    false
                });
            }
            added.get() > REMEMBERED_MANA
        })
    })
}

/// Whether an ability of a card of the game reads every name chosen for its source, as "goad all
/// creatures with a name chosen for this enchantment" does: a source with several that leaves while
/// that ability waits outgrows Small ([`vellum_engine::card::DesignationEffect::GoadNamedHere`]).
pub(super) fn keeps_names(table: &GameTable) -> bool {
    table.indices::<LargeCardIx>().any(|card| {
        (table.def(card).faces.iter())
            .flat_map(|face| face.abilities.iter().chain(face.grants))
            .any(vellum_engine::card::Ability::goads_named_here)
    })
}

/// Whether a card of the game counts the name stickers on itself, as "the number of o's in name
/// stickers on this enchantment" does: a source that leaves while that ability waits is remembered
/// under its changed name, which only Large holds.
pub(super) fn counts_own_stickers(table: &GameTable) -> bool {
    table.indices::<LargeCardIx>().any(|card| {
        let mut counts = false;
        table.def(card).walk(&mut |node| {
            counts |= matches!(
                node,
                Node::Amount(Amount::NameStickers {
                    on: Some(Objects::This),
                    ..
                })
            );
        });
        counts
    })
}

/// Whether a card of the game sets names and a card compares names with an object, as "all tokens
/// with the same name as that creature" does: a renamed permanent that has left is remembered
/// under its changed name, which only Large holds.
pub(super) fn compares_set_names(table: &GameTable) -> bool {
    table.can(Capability::SetsNames)
        && table.indices::<LargeCardIx>().any(|card| {
            let mut compares = false;
            table.def(card).walk(&mut |node| {
                compares |= matches!(node, Node::Filter(Filter::SameNameAs(_)));
            });
            compares
        })
}
