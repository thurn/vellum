//! How creatures assign their combat damage ([`crate::Governed::AssignsCombatDamage`]), as
//! Oracle prints it.

use super::Ctx;
use crate::ability::Ability;
use crate::continuous::{Assigns, CrewPower, Governed};
use crate::effect::Objects;
use crate::ids::Zone;

/// "Tripled": a power that is `factor` times as great.
fn times_as_great(factor: u8) -> String {
    match factor {
        2 => "doubled".to_owned(),
        3 => "tripled".to_owned(),
        _ => format!("multiplied by {factor}"),
    }
}

impl Ctx {
    /// "Each creature assigns combat damage equal to its toughness rather than its power.",
    /// "You may have this creature assign its combat damage as though it weren't blocked." and
    /// "This creature assigns no combat damage this turn." `when` follows the rest: "" of a
    /// static ability, " this turn" of a resolved effect's.
    pub(super) fn damage_assignment(
        &mut self,
        creatures: Objects,
        by: Assigns,
        when: &str,
    ) -> String {
        // Chosen for all of them at once, so said of them together.
        if by == Assigns::AlwaysAsThoughUnblocked {
            let creatures = self.objects(creatures);
            let creatures = creatures.strip_prefix("all ").unwrap_or(&creatures);
            return format!(
                "{creatures} assign their combat damage{when} as though they weren't blocked"
            );
        }
        if by == Assigns::DividedByYou {
            let creatures = self.one_at_a_time(creatures);
            let creatures = creatures.replace("that's attacking", "attacking");
            return format!(
                "rather than the attacking player, you assign the combat damage of {creatures}{when}. \
                 You can divide that creature's combat damage as you choose among any of the \
                 creatures blocking it"
            );
        }
        let creatures_text = match self.first_beside_a_target(creatures) {
            Some(first) => first.to_owned(),
            None => self.one_at_a_time(creatures),
        };
        match by {
            Assigns::Toughness => format!(
                "{creatures_text} assigns combat damage equal to its toughness rather than its power{when}"
            ),
            Assigns::PositivePower => format!(
                "if {creatures_text}'s power is negative, it assigns combat damage as though its power were positive{when}"
            ),
            Assigns::DividedAmongDefendingAndCreatures => format!(
                "you may assign {creatures_text}'s combat damage divided as you choose among defending player and/or any number of creatures they control{when}"
            ),
            Assigns::Nothing => format!("{creatures_text} assigns no combat damage{when}"),
            Assigns::ToOneDefendingCreature => format!(
                "if {creatures_text} is unblocked, you may have it assign its combat damage to a creature defending player controls{when}"
            ),
            Assigns::AsThoughUnblocked
            | Assigns::AlwaysAsThoughUnblocked
            | Assigns::DividedByYou => {
                if creatures == Objects::AttachedTo {
                    // The attached creature's controller is who is asked, who need not be you.
                    format!(
                        "{creatures_text}'s controller may have it assign its combat damage as though it weren't blocked{when}"
                    )
                } else if let Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                } = creatures
                {
                    let each = self.every_object(Zone::Battlefield, filter, false);
                    format!(
                        "for each {each}, you may have that creature assign its combat damage as though it weren't blocked{when}"
                    )
                } else {
                    format!(
                        "you may have {creatures_text} assign its combat damage as though it weren't blocked{when}"
                    )
                }
            }
        }
    }

    /// "Each creature you control with toughness greater than its power stations permanents using
    /// its toughness rather than its power." ([`crate::Governed::StationsWith`]).
    pub(super) fn stationing(&mut self, creatures: Objects, by: Assigns) -> String {
        let creatures = self.one_at_a_time(creatures);
        match by {
            Assigns::Toughness => {
                format!("{creatures} stations permanents using its toughness rather than its power")
            }
            Assigns::PositivePower
            | Assigns::Nothing
            | Assigns::AsThoughUnblocked
            | Assigns::AlwaysAsThoughUnblocked
            | Assigns::DividedAmongDefendingAndCreatures
            | Assigns::DividedByYou
            | Assigns::ToOneDefendingCreature => "[unsupported way to station]".to_owned(),
        }
    }

    /// "This creature stations Spacecraft as though its power were tripled."
    /// ([`crate::Governed::StationsWithPowerTimes`]).
    pub(super) fn stationing_times(&mut self, creatures: Objects, factor: u8) -> String {
        let (creatures, times) = (self.one_at_a_time(creatures), times_as_great(factor));
        format!("{creatures} stations Spacecraft as though its power were {times}")
    }

    /// "Sulu stations Spacecraft and crews Vehicles as though his power were tripled.": both of the
    /// same creatures by the same factor, in the same paragraph.
    pub(super) fn stationing_and_crewing(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let Governed::StationsWithPowerTimes { creatures, factor } = before.rule()?.what else {
            return None;
        };
        let Governed::CrewsWith {
            creatures: crewing,
            by: CrewPower::Times(times),
        } = ability.rule()?.what
        else {
            return None;
        };
        if creatures != crewing
            || factor != times
            || before.condition().is_some()
            || ability.condition().is_some()
        {
            return None;
        }
        let creatures = super::words::capitalized(&self.one_at_a_time(creatures));
        let times = times_as_great(factor);
        Some(format!(
            "{creatures} stations Spacecraft and crews Vehicles as though its power were {times}."
        ))
    }

    /// "This creature saddles Mounts and crews Vehicles as though its power were 2 greater." and
    /// "... using its toughness rather than its power." ([`crate::Governed::CrewsWith`]), or "This
    /// creature crews Vehicles as though its power were 2 greater." and "This creature crews
    /// Vehicles using its toughness rather than its power."
    pub(super) fn crewing(&mut self, creatures: Objects, by: CrewPower) -> String {
        let creatures = self.one_at_a_time(creatures);
        let how = match by {
            CrewPower::Plus(n) => format!("as though its power were {n} greater"),
            CrewPower::PlusToCrew(n) => {
                return format!("{creatures} crews Vehicles as though its power were {n} greater");
            }
            CrewPower::Toughness => "using its toughness rather than its power".to_owned(),
            CrewPower::Times(factor) => {
                let times = times_as_great(factor);
                return format!("{creatures} crews Vehicles as though its power were {times}");
            }
            CrewPower::ToughnessToCrew => {
                return format!(
                    "{creatures} crews Vehicles using its toughness rather than its power"
                );
            }
        };
        format!("{creatures} saddles Mounts and crews Vehicles {how}")
    }

    /// "Each creature", "each creature you control": the creatures a filter accepts, one at a
    /// time.
    fn one_at_a_time(&mut self, creatures: Objects) -> String {
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = creatures
        {
            format!(
                "each {}",
                self.every_object(Zone::Battlefield, filter, false)
            )
        } else {
            self.objects(creatures)
        }
    }

    /// "Enchanted permanent can't crew Vehicles" ([`crate::Governed::Crew`]).
    pub(super) fn cant_crew(&mut self, creatures: Objects) -> String {
        format!("{} can't crew Vehicles", self.objects(creatures))
    }

    /// "Enchanted creature can't transform" and "Non-Human Werewolves you control can't transform"
    /// ([`crate::Governed::Transform`]).
    pub(super) fn cant_transform(&mut self, permanents: Objects) -> String {
        format!("{} can't transform", self.banned_creatures(permanents))
    }

    /// "Enchanted permanent can't attack, block, or crew Vehicles." and "Enchanted creature can't
    /// attack, block, or transform.": a ban on attacking and blocking, and one on crewing or
    /// transforming of the same creatures in the same paragraph.
    pub(super) fn cant_attack_block_or(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let Governed::AttackOrBlock(first) = before.rule()?.what else {
            return None;
        };
        let what = ability.rule()?.what;
        let (second, third) = if let Governed::Crew(second) = what {
            (second, "crew Vehicles")
        } else if let Governed::Transform(second) = what {
            (second, "transform")
        } else {
            return None;
        };
        if first != second || before.condition().is_some() || ability.condition().is_some() {
            return None;
        }
        let creatures = super::words::capitalized(&self.objects(first));
        Some(format!("{creatures} can't attack, block, or {third}."))
    }
}
