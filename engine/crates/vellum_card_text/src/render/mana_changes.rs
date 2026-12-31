//! The template of a change to the mana a permanent makes ([`ManaChange`]): "whenever you tap a
//! land for {C}, add an additional {C}".

use super::Ctx;
use super::filters::Kind;
use crate::continuous::{Added, ChosenManaAmount, ManaChange, Tapped};
use crate::filter::Filter;
use crate::{Ability, Behavior, ManaColor, ManaSet};

impl Ctx {
    /// A permanent's ability that changes the mana another makes, with its "if" after the trigger
    /// event and what it does after it adds the mana: "whenever a player taps a land for mana, if
    /// this creature is tapped, that player adds one mana [...]. Then that land deals 1 damage to
    /// that player."
    pub(super) fn mana_change_ability(&mut self, ability: &Ability) -> Vec<String> {
        let change = ability.changes_mana().expect("mana change ability");
        let mut clause = self.mana_change_clause(change);
        if let Some(condition) = ability.condition() {
            let condition = self.condition(*condition);
            if let Some((event, rest)) = clause.split_once(", ") {
                clause = format!("{event}, if {condition}, {rest}");
            }
        }
        let mut clauses = vec![clause];
        if let ManaChange::MayAddRestricted {
            tapped,
            instead,
            spend,
            ..
        } = change
        {
            // "If that Island is snow, its controller may add an additional {U}{U} instead."
            if let Some((filter, more)) = instead {
                let what = self
                    .noun(*tapped, Kind::Permanent)
                    .singular(Kind::Permanent);
                let is = self
                    .noun(*filter, Kind::Permanent)
                    .singular(Kind::Permanent);
                let is = is.strip_suffix(" permanent").unwrap_or(&is);
                let mana = fixed_mana(Added::Of(*more));
                clauses.push(format!(
                    "if that {what} is {is}, its controller may add {mana} instead"
                ));
            }
            let spend = self.spend_only(spend, "");
            clauses.push(spend.trim_end_matches('.').to_owned());
        }
        if let Some(effect) = ability.after_added_mana() {
            let after = self.body(Behavior::Data(effect));
            clauses.extend(after.into_iter().enumerate().map(|(i, said)| {
                if i == 0 { format!("then {said}") } else { said }
            }));
        }
        clauses
    }

    /// "If tapped for mana, Plains produce {R}, Swamps produce {G}, Mountains produce {W}, and Forests
    /// produce {B} instead of any other type.": several of the next abilities said in one sentence,
    /// each a [`ManaChange::ReplaceType`] of the permanents of one land type. With how many they are.
    pub(super) fn types_replaced(&mut self, abilities: &[Ability]) -> Option<(String, usize)> {
        let of_type = |ability: &Ability| match ability.changes_mana() {
            Some(&ManaChange::ReplaceType {
                tapped: tapped @ Filter::SubtypeWord(_),
                to,
            }) => Some((tapped, to)),
            _ => None,
        };
        let changes: Vec<_> = abilities.iter().map_while(of_type).collect();
        if changes.len() < 2 {
            return None;
        }
        let each: Vec<String> = (changes.iter())
            .map(|&(tapped, to)| {
                let lands = self.noun(tapped, Kind::Permanent).plural(Kind::Permanent);
                let mana = super::words::mana_set(ManaSet::one(to));
                format!("{lands} produce {mana}")
            })
            .collect();
        let each = super::words::list(&each, "and");
        let text = format!("If tapped for mana, {each} instead of any other type.");
        Some((text, changes.len()))
    }

    /// A mana change clause, used by both [`crate::Effect::ChangeMana`] and [`crate::AbilityKind::ManaChange`].
    pub(super) fn mana_change_clause(&mut self, change: &ManaChange) -> String {
        match *change {
            ManaChange::Adds {
                tapped,
                added,
                produced,
            } => match tapped {
                Tapped::AttachedTo => {
                    let what = self.attached_to();
                    let mana = match added {
                        Added::TypeProduced => {
                            let noun = what.strip_prefix("enchanted ").unwrap_or("permanent");
                            format!("one mana of any type that {noun} produced")
                        }
                        Added::TypeProducedPerNamesake(&filter) => {
                            let noun = what.strip_prefix("enchanted ").unwrap_or("permanent");
                            self.per_namesake(noun, filter)
                        }
                        Added::Counted(color, &amount) => self.counted_mana(color, amount),
                        Added::Of(_) | Added::ChosenColor | Added::AnyColor(_) => fixed_mana(added),
                    };
                    let made = produced_mana(produced);
                    format!("whenever {what} is tapped for {made}, its controller adds {mana}")
                }
                Tapped::A(filter) | Tapped::Your(filter) | Tapped::ForItsController(filter) => {
                    let noun = self.noun(filter, Kind::Permanent);
                    let what = noun.indefinite(Kind::Permanent);
                    let mana = match added {
                        Added::TypeProduced => {
                            let singular = noun.singular(Kind::Permanent);
                            let referent = singular.strip_prefix("nonland ").unwrap_or(&singular);
                            let referent = (referent.split_once(" with the same name"))
                                .map_or(referent, |(kind, _)| kind);
                            format!("one mana of any type that {referent} produced")
                        }
                        Added::TypeProducedPerNamesake(&filter) => {
                            let tapped = noun.singular(Kind::Permanent);
                            self.per_namesake(&tapped, filter)
                        }
                        Added::Counted(color, &amount) => self.counted_mana(color, amount),
                        Added::Of(_) | Added::ChosenColor | Added::AnyColor(_) => fixed_mana(added),
                    };
                    let made = produced_mana(produced);
                    // Oracle text says this of a land that "is tapped", whose controller taps it.
                    if let Added::TypeProducedPerNamesake(_) = added {
                        return format!(
                            "whenever {what} you control is tapped for {made}, add {mana}"
                        );
                    }
                    if matches!(tapped, Tapped::Your(_)) {
                        format!("whenever you tap {what} for {made}, add {mana}")
                    } else if change.adds_for_its_controller() {
                        format!("whenever {what} is tapped for {made}, its controller adds {mana}")
                    } else {
                        format!("whenever a player taps {what} for {made}, that player adds {mana}")
                    }
                }
            },
            ManaChange::AddsChosenColor { source } => {
                let what = self
                    .noun(source, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "whenever {what}'s ability causes you to add one or more mana of the chosen color, add an additional one mana of that color"
                )
            }
            ManaChange::AddsWhenTappedForChosenColor { tapped } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "whenever {what} is tapped for mana of the chosen color, its controller adds an additional one mana of that color"
                )
            }
            ManaChange::MayAddRestricted { tapped, added, .. } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let mana = fixed_mana(Added::Of(added));
                format!("whenever {what} is tapped for mana, its controller may add {mana}")
            }
            ManaChange::ReplaceIfAtLeast { .. }
            | ManaChange::ReplaceWithChosen { .. }
            | ManaChange::ReplaceType { .. }
            | ManaChange::ColorlessOf { .. }
            | ManaChange::ChosenColorInstead { .. }
            | ManaChange::ColoredBecomes(_)
            | ManaChange::Multiplies { .. } => self.replaced_mana_clause(change),
        }
    }

    /// The clause of a [`ManaChange`] that replaces the mana a permanent makes: "if you tap a land for
    /// mana, it produces ...".
    fn replaced_mana_clause(&mut self, change: &ManaChange) -> String {
        match *change {
            ManaChange::ReplaceIfAtLeast {
                tapped,
                min_amount,
                replacement,
            } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let quantity = at_least(min_amount);
                let mana = super::words::mana_set(replacement);
                format!(
                    "if {what} is tapped for {quantity}, it produces {mana} instead of any other type and amount"
                )
            }
            ManaChange::ReplaceWithChosen {
                tapped,
                amount: ChosenManaAmount::One,
            } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "if you tap {what} for mana, it produces one mana of a color of your choice instead of any other type and amount"
                )
            }
            ManaChange::ReplaceWithChosen {
                tapped,
                amount: ChosenManaAmount::Same,
            } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "if {what} is tapped for mana, it produces mana of a color of your choice instead of any other type"
                )
            }
            ManaChange::ReplaceType { tapped, to } if to != ManaColor::Colorless => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let mana = super::words::mana_set(ManaSet::one(to));
                format!(
                    "if {what} is tapped for mana, it produces {mana} instead of any other type"
                )
            }
            ManaChange::ReplaceType { tapped, .. } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "if a player taps {what} for mana, it produces colorless mana instead of any other type"
                )
            }
            ManaChange::ColorlessOf { permanents, color } => {
                let what = self.objects(permanents);
                let color = super::words::mana_color(color);
                format!(
                    "if {what} is tapped for mana, it produces colorless mana instead of {color} mana"
                )
            }
            ManaChange::ChosenColorInstead { tapped } => {
                let what = self.noun(tapped, Kind::Permanent).plural(Kind::Permanent);
                format!(
                    "{what} tapped for mana produce mana of the chosen color instead of any other color"
                )
            }
            ManaChange::ColoredBecomes(color) => format!(
                "spells and abilities you control that would add colored mana instead add that much {} mana",
                super::words::mana_color(color)
            ),
            ManaChange::Multiplies { tapped, by } => {
                let what = self
                    .noun(tapped, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let times = match by {
                    2 => "twice".to_owned(),
                    3 => "three times".to_owned(),
                    n => format!("{n} times"),
                };
                format!(
                    "if you tap {what} for mana, it produces {times} as much of that mana instead"
                )
            }
            ManaChange::Adds { .. }
            | ManaChange::MayAddRestricted { .. }
            | ManaChange::AddsChosenColor { .. }
            | ManaChange::AddsWhenTappedForChosenColor { .. } => {
                unreachable!("adds mana, and replaces none")
            }
        }
    }

    /// What [`Added::TypeProducedPerNamesake`] of `filter` adds for a `tapped` permanent.
    fn per_namesake(&mut self, tapped: &str, filter: crate::Filter) -> String {
        let others = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        format!(
            "an additional one mana of any type that {tapped} produced for each other {others} \
             with the same name as it"
        )
    }

    /// "An additional {G} for each Elf on the battlefield": what [`Added::Counted`] adds.
    fn counted_mana(&mut self, color: crate::ManaColor, amount: crate::Amount) -> String {
        let one = super::words::mana_set(crate::ManaSet::one(color));
        match amount {
            crate::Amount::Count(objects) => {
                format!(
                    "an additional {one} for each {}",
                    self.one_of_counted(*objects)
                )
            }
            other => format!(
                "an additional amount of {one} equal to {}",
                self.amount(other)
            ),
        }
    }
}

/// "An additional {G}", "an additional one mana of any color": what a mana change adds, for mana that
/// does not depend on the type the tap made.
fn fixed_mana(added: Added) -> String {
    match added {
        Added::Of(set) => format!("an additional {}", super::words::mana_set(set)),
        Added::ChosenColor => "an additional one mana of the chosen color".to_owned(),
        Added::AnyColor(1) => "an additional one mana of any color".to_owned(),
        Added::AnyColor(n) => format!(
            "an additional {} mana in any combination of colors",
            super::words::number(n)
        ),
        Added::TypeProduced | Added::TypeProducedPerNamesake(_) | Added::Counted(..) => {
            unreachable!("said with what it depends on")
        }
    }
}

/// What a land is tapped for where an effect asks for `least` mana or more: "two or more mana", or
/// "mana" where any amount will do.
fn at_least(least: u8) -> String {
    if least <= 1 {
        "mana".to_owned()
    } else {
        format!("{} or more mana", super::words::number(least))
    }
}

/// What a permanent is tapped for: "mana", or the type a mana change asks for, as "{C}".
fn produced_mana(produced: Option<crate::ManaColor>) -> String {
    match produced {
        Some(color) => super::words::mana_set(crate::ManaSet::one(color)),
        None => "mana".to_owned(),
    }
}
