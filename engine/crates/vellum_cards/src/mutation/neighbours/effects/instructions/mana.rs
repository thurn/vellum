//! Neighbours of instructions and mana abilities that add mana.

use vellum_card::words::Words;
use vellum_card::{
    Ability, AlsoPays, Amount, BasicLandTypes, Behavior, Colors, Effect, Face, ManaColor,
    ManaRestriction, ManaSet, RuleChange, Term, ZoneSet,
};
use vellum_kernel::table::is_simple;

use super::super::super::abilities::{Placed, mana_ability, playable_mana, preserve};
use super::super::super::targets::{self, Scope};
use super::super::super::{Neighbours, costs, here, leak, leak_slice, operands};
use super::{Kind, player_count};

/// Change the recipient or the amount, keeping the kind of mana and any spending deadline.
pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::AddManaOfKind {
            player,
            kind,
            amount,
        } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaOfKind {
                player,
                kind,
                amount,
            },
            add,
        ),
        Effect::AddManaUntilEndOfCombat {
            player,
            color,
            amount,
        } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaUntilEndOfCombat {
                player,
                color,
                amount,
            },
            add,
        ),
        Effect::AddManaOfOneColor { player, amount } => player_count(
            player,
            amount,
            |player, amount| Effect::AddManaOfOneColor { player, amount },
            add,
        ),
        Effect::AddManaInAnyCombination {
            player,
            amount,
            colors,
        } => {
            player_count(
                player,
                amount,
                |player, amount| Effect::AddManaInAnyCombination {
                    player,
                    amount,
                    colors,
                },
                add,
            );
            let all = Colors(0b1_1111);
            if colors != all {
                let changed = Effect::AddManaInAnyCombination {
                    player,
                    amount,
                    colors: all,
                };
                add(Kind::ManaProduct, "of any color".to_owned(), changed);
            }
        }
        _ => unreachable!("only instructions that add an amount of mana"),
    }
}

/// Neighbours of a mana ability's product: colour swaps (which never stand in for a count) and
/// amount changes on each term (retaining colour and counting only valid mutants).
pub(in super::super::super) fn ability_products(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    valid: &Placed,
) -> Neighbours<Ability> {
    // A mana ability's body always adds its mana to its controller (`Players::You`); its
    // constructors (`Ability::mana`, `Ability::mana_of`, `Ability::mana_then`) allow no other
    // recipient. Record exact single-occurrence coverage for that player node.
    if let Behavior::Data(
        Effect::AddMana { player, .. }
        | Effect::AddProduct { player }
        | Effect::Sequence([Effect::AddMana { player, .. }, ..]),
    ) = ability.body()
    {
        operands::fixed_player(*player);
    }
    let product = ability.produces();
    if product == ManaSet::NONE {
        let mut out = term_amounts(ability, valid);
        spend_and_control(ability, valid, &mut out);
        return out;
    }
    let native = face.map_or(0, |face| {
        BasicLandTypes::of(face.subtypes.read(&Words::NONE))
            .mana()
            .intrinsic_mana()
    });
    let other_simple = siblings
        .iter()
        .filter(|other| !std::ptr::eq(*other, ability) && is_simple(other))
        .fold(native, |colors, other| colors | other.produces().colors);
    let mut out = Vec::new();
    // Swap one colour bit for another; this is a colour change, not an amount site.
    if let Some(from) = ManaColor::ALL
        .into_iter()
        .find(|&color| product.includes(color))
        && let Some(to) = ManaColor::ALL.into_iter().find(|&color| {
            let bit = ManaSet::one(color).colors;
            (bit & product.colors) == 0 && (!is_simple(ability) || (bit & other_simple) == 0)
        })
    {
        let colors = (product.colors & !ManaSet::one(from).colors) | ManaSet::one(to).colors;
        let changed = mana_ability(
            ability,
            *ability.cost(),
            ManaSet { colors, ..product },
            ability.after_mana(),
        );
        if playable_mana(&changed, face.is_none()) && valid(changed).is_ok() {
            out.push((format!("{from:?} to {to:?}"), changed));
        }
    }
    let mut amount_mutants = Vec::new();
    for amount in costs::unsigned(product.amount).filter(|n| (1..=3).contains(n)) {
        // A ManaSet chooses once for the whole amount. Changing the amount
        // must not also let the controller split that choice between colors.
        let changed = mana_ability(
            ability,
            *ability.cost(),
            ManaSet { amount, ..product },
            ability.after_mana(),
        );
        if playable_mana(&changed, face.is_none()) && valid(changed).is_ok() {
            amount_mutants.push((format!("amount {amount}"), changed));
        }
    }
    out.extend(here(
        "Amount",
        &Amount::Fixed(product.amount),
        amount_mutants,
    ));
    spend_and_control(ability, valid, &mut out);
    out
}

/// Neighbours of a mana ability's `if_you_control` filter and `spent_only` spending
/// restriction (its cast filter, any filter on the sources of abilities it pays for, and any rider's players).
fn spend_and_control(ability: &Ability, valid: &Placed, out: &mut Neighbours<Ability>) {
    if let Some(filter) = ability.only_if_you_control() {
        let found = targets::filters_matching(*filter, Scope::Battlefield, &|f| {
            valid(ability.if_you_control(leak(f))).is_ok()
        });
        for (name, f) in found {
            out.push((
                format!("if you control {name}"),
                ability.if_you_control(leak(f)),
            ));
        }
    }
    if let Some(restriction) = ability.spend() {
        let cast_found = targets::filters_matching(restriction.cast, Scope::Stack, &|cast| {
            let next = ManaRestriction {
                cast,
                ..*restriction
            };
            valid(ability.spent_only(leak(next))).is_ok()
        });
        for (name, cast) in cast_found {
            let next = ManaRestriction {
                cast,
                ..*restriction
            };
            out.push((format!("spend cast {name}"), ability.spent_only(leak(next))));
        }
        if restriction.from != ZoneSet::ALL {
            for (name, from) in [("any zone", ZoneSet::ALL), ("hand", ZoneSet::HAND)] {
                let next = ManaRestriction {
                    from,
                    ..*restriction
                };
                let changed = ability.spent_only(leak(next));
                if from != restriction.from && valid(changed).is_ok() {
                    out.push((format!("spend on spells from {name}"), changed));
                }
            }
        }
        if restriction.also == AlsoPays::EquipAbilities {
            let next = ManaRestriction {
                also: AlsoPays::Nothing,
                ..*restriction
            };
            out.push((
                "not for equip abilities".to_owned(),
                ability.spent_only(leak(next)),
            ));
        }
        if let Some(filter) = restriction.also.ability_sources() {
            let any_zone = matches!(restriction.also, AlsoPays::AbilitiesOfSources(_));
            let also = |f| {
                if any_zone {
                    AlsoPays::AbilitiesOfSources(leak(f))
                } else {
                    AlsoPays::AbilitiesOf(leak(f))
                }
            };
            let also_found = targets::filters_matching(*filter, Scope::Battlefield, &|f| {
                let next = ManaRestriction {
                    also: also(f),
                    ..*restriction
                };
                valid(ability.spent_only(leak(next))).is_ok()
            });
            for (name, f) in also_found {
                let next = ManaRestriction {
                    also: also(f),
                    ..*restriction
                };
                out.push((
                    format!("spend abilities {name}"),
                    ability.spent_only(leak(next)),
                ));
            }
        }
        if let Some(rider) = restriction.rider {
            let players_found = operands::chooser_matching(rider.players, &|players| {
                let next_rider = leak(RuleChange { players, ..*rider });
                let next = ManaRestriction {
                    rider: Some(next_rider),
                    ..*restriction
                };
                valid(ability.spent_only(leak(next))).is_ok()
            });
            for (name, players) in players_found {
                let next_rider = leak(RuleChange { players, ..*rider });
                let next = ManaRestriction {
                    rider: Some(next_rider),
                    ..*restriction
                };
                out.push((
                    format!("spend rider {name}"),
                    ability.spent_only(leak(next)),
                ));
            }
        }
    }
}

/// Neighbours of each term's amount in an [`Ability::mana_of`] product.
fn term_amounts(ability: &Ability, valid: &Placed) -> Neighbours<Ability> {
    let terms = ability.product();
    let mut out = Vec::new();
    for (index, &term) in terms.iter().enumerate() {
        let candidates: Neighbours<Amount> = match term.amount {
            Amount::Fixed(n) => costs::unsigned(n)
                .filter(|&v| v >= 1)
                .map(|v| (format!("amount {v}"), Amount::Fixed(v)))
                .collect(),
            other => operands::other_amounts(other),
        };
        let mut valid_mutants = Vec::new();
        for (name, amount) in candidates {
            let mut next = terms.to_vec();
            next[index].amount = amount;
            if let Some(changed) = with_terms(ability, &next)
                && valid(changed).is_ok()
            {
                let label = if terms.len() > 1 {
                    format!("term {index} {name}")
                } else {
                    name
                };
                valid_mutants.push((label, changed));
            }
        }
        out.extend(here("Amount", &term.amount, valid_mutants));
    }
    out
}

/// Builds a mana ability with `terms`, keeping its cost, restriction and other fields.
fn with_terms(ability: &Ability, terms: &[Term]) -> Option<Ability> {
    let mut changed = match terms {
        [only] => match only.as_set() {
            Some(set) if (1..=3).contains(&set.amount) => Ability::mana(*ability.cost(), set),
            Some(_) => return None,
            None => Ability::mana_of(*ability.cost(), leak_slice(terms.to_vec())),
        },
        _ => Ability::mana_of(*ability.cost(), leak_slice(terms.to_vec())),
    };
    if let Some(filter) = ability.only_if_you_control() {
        changed = changed.if_you_control(filter);
    }
    if let Some(restriction) = ability.spend() {
        changed = changed.spent_only(restriction);
    }
    Some(preserve(ability, changed))
}
