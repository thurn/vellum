//! Neighbours of a change to the mana a permanent makes ([`ManaChange`]).

use vellum_card::{
    Ability, Added, ChosenManaAmount, Filter, ManaChange, ManaColor, ManaSet, Tapped, Types,
};

use super::{Kind, costs, leak};

/// `ability` with `changed` as its change to mana, and the same "if" and instruction after the mana.
fn changing(ability: &Ability, changed: ManaChange) -> Ability {
    let mut new = Ability::mana_change(leak(changed));
    if let Some(condition) = ability.condition() {
        new = new.only_if(condition);
    }
    if let Some(effect) = ability.after_added_mana() {
        new = new.effect(effect);
    }
    new
}

/// Neighbours of a permanent's mana-changing ability ([`ManaChange`]).
#[allow(clippy::too_many_lines, reason = "one match arm per kind of change")]
pub(super) fn mana_changes(
    ability: &Ability,
    change: &ManaChange,
) -> Vec<(&'static str, Kind, String, Ability)> {
    let mut out = Vec::new();
    let mut push = |name: String, changed: ManaChange| {
        out.push((
            "mana change",
            Kind::ManaProduct,
            name,
            changing(ability, changed),
        ));
    };
    match *change {
        ManaChange::Adds {
            tapped,
            added,
            produced,
        } => {
            let adds = |tapped| ManaChange::Adds {
                tapped,
                added,
                produced,
            };
            // "For {C}" as "for mana": a tap for another type adds the mana too.
            if produced.is_some() {
                push(
                    "any mana produced".to_owned(),
                    ManaChange::Adds {
                        tapped,
                        added,
                        produced: None,
                    },
                );
            }
            match tapped {
                Tapped::A(filter) => {
                    push("your permanents".to_owned(), adds(Tapped::Your(filter)));
                    for (name, f) in super::filters(filter) {
                        push(name, adds(Tapped::A(f)));
                    }
                }
                Tapped::Your(filter) => {
                    push(
                        "any player's permanents".to_owned(),
                        adds(Tapped::A(filter)),
                    );
                    for (name, f) in super::filters(filter) {
                        push(name, adds(Tapped::Your(f)));
                    }
                }
                Tapped::ForItsController(filter) => {
                    push("your permanents".to_owned(), adds(Tapped::Your(filter)));
                    for (name, f) in super::filters(filter) {
                        push(name, adds(Tapped::ForItsController(f)));
                    }
                }
                Tapped::AttachedTo => {
                    push(
                        "your lands".to_owned(),
                        adds(Tapped::Your(Filter::Types(Types::LAND))),
                    );
                }
            }
            if let Added::TypeProducedPerNamesake(filter) = added {
                push(
                    "one mana whatever the namesakes".to_owned(),
                    ManaChange::Adds {
                        tapped,
                        added: Added::TypeProduced,
                        produced,
                    },
                );
                for (name, f) in super::filters(*filter) {
                    push(
                        format!("namesakes: {name}"),
                        ManaChange::Adds {
                            tapped,
                            added: Added::TypeProducedPerNamesake(leak(f)),
                            produced,
                        },
                    );
                }
            }
            if let Added::Counted(color, amount) = added {
                let other = match color {
                    ManaColor::Green => ManaColor::Blue,
                    _ => ManaColor::Green,
                };
                let mut counted = |name, color, amount| {
                    push(
                        name,
                        ManaChange::Adds {
                            tapped,
                            added: Added::Counted(color, amount),
                            produced,
                        },
                    );
                };
                counted(format!("counted mana is {other:?}"), other, amount);
                for (name, neighbour) in crate::operands::amounts(*amount) {
                    counted(format!("counted: {name}"), color, leak(neighbour));
                }
            }
            if let Added::AnyColor(n) = added {
                for v in costs::unsigned(n).filter(|&v| v > 0) {
                    push(
                        format!("any color {v}"),
                        ManaChange::Adds {
                            tapped,
                            added: Added::AnyColor(v),
                            produced,
                        },
                    );
                }
            }
        }
        ManaChange::AddsChosenColor { source } => {
            // Every tap adds the mana, whatever color it made.
            push(
                "any mana produced".to_owned(),
                ManaChange::adds(Tapped::Your(source), Added::ChosenColor),
            );
            for (name, f) in super::filters(source) {
                push(name, ManaChange::AddsChosenColor { source: f });
            }
        }
        ManaChange::AddsWhenTappedForChosenColor { tapped } => {
            // Every tap adds the mana, whatever color it made.
            push(
                "any mana produced".to_owned(),
                ManaChange::adds(Tapped::A(tapped), Added::ChosenColor),
            );
            push(
                "your permanents".to_owned(),
                ManaChange::AddsChosenColor { source: tapped },
            );
            for (name, tapped) in super::filters(tapped) {
                push(name, ManaChange::AddsWhenTappedForChosenColor { tapped });
            }
        }
        ManaChange::Multiplies { tapped, by } => {
            for (name, f) in super::filters(tapped) {
                push(name, ManaChange::Multiplies { tapped: f, by });
            }
            for v in costs::unsigned(by).filter(|&v| v > 1) {
                push(
                    format!("multiply by {v}"),
                    ManaChange::Multiplies { tapped, by: v },
                );
            }
        }
        ManaChange::ReplaceWithChosen { tapped, amount } => {
            push(
                "colorless mana, as much as it was".to_owned(),
                ManaChange::ReplaceType {
                    tapped,
                    to: ManaColor::Colorless,
                },
            );
            if amount == ChosenManaAmount::Same {
                push(
                    "one mana, however much it was".to_owned(),
                    ManaChange::ReplaceWithChosen {
                        tapped,
                        amount: ChosenManaAmount::One,
                    },
                );
            }
            for (name, tapped) in super::filters(tapped) {
                push(name, ManaChange::ReplaceWithChosen { tapped, amount });
            }
        }
        ManaChange::ChosenColorInstead { tapped } => {
            push(
                "colorless mana, whatever the color".to_owned(),
                ManaChange::ReplaceType {
                    tapped,
                    to: ManaColor::Colorless,
                },
            );
            push(
                "a color chosen for each tap".to_owned(),
                ManaChange::ReplaceWithChosen {
                    tapped,
                    amount: ChosenManaAmount::Same,
                },
            );
            for (name, tapped) in super::filters(tapped) {
                push(name, ManaChange::ChosenColorInstead { tapped });
            }
        }
        ManaChange::ColorlessOf { permanents, color } => {
            let other = if color == ManaColor::White {
                ManaColor::Blue
            } else {
                ManaColor::White
            };
            push(
                format!("instead of {other:?} mana"),
                ManaChange::ColorlessOf {
                    permanents,
                    color: other,
                },
            );
        }
        ManaChange::ColoredBecomes(to) => {
            let other = if to == ManaColor::Blue {
                ManaColor::Green
            } else {
                ManaColor::Blue
            };
            push(format!("{other:?} mana"), ManaChange::ColoredBecomes(other));
        }
        ManaChange::ReplaceType { tapped, to } => {
            push(
                "one mana, however much it was".to_owned(),
                ManaChange::ReplaceIfAtLeast {
                    tapped,
                    min_amount: 1,
                    replacement: ManaSet::one(to),
                },
            );
            let other = if to == ManaColor::Blue {
                ManaColor::Green
            } else {
                ManaColor::Blue
            };
            let changed = ManaChange::ReplaceType { tapped, to: other };
            push(format!("{other:?} mana"), changed);
            for (name, tapped) in super::filters(tapped) {
                push(name, ManaChange::ReplaceType { tapped, to });
            }
        }
        ManaChange::MayAddRestricted {
            tapped,
            added,
            instead,
            spend,
        } => {
            // The mana pays for anything, and is added to every tap.
            push(
                "unrestricted mana".to_owned(),
                ManaChange::adds(Tapped::A(tapped), Added::Of(added)),
            );
            if instead.is_some() {
                push(
                    "the same mana for each".to_owned(),
                    ManaChange::MayAddRestricted {
                        tapped,
                        added,
                        instead: None,
                        spend,
                    },
                );
            }
            for (name, tapped) in super::filters(tapped) {
                push(
                    name,
                    ManaChange::MayAddRestricted {
                        tapped,
                        added,
                        instead,
                        spend,
                    },
                );
            }
        }
        ManaChange::ReplaceIfAtLeast {
            tapped,
            min_amount,
            replacement,
        } => {
            for (name, f) in super::filters(tapped) {
                push(
                    name,
                    ManaChange::ReplaceIfAtLeast {
                        tapped: f,
                        min_amount,
                        replacement,
                    },
                );
            }
        }
    }
    out
}
