//! The checks of a filter: the players and objects it names, and the values it compares with.

use super::super::{Checked, Malformed, Scope, both};
use crate::effect::{Amount, Comparison, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::trigger::CastNumber;

/// [`Filter::BandedWithThis`] anywhere but as the recipients of a static prevention of damage.
pub(in crate::check) const BANDED_ELSEWHERE: Malformed = Malformed::NotYet(
    "creatures banded with this outside the recipients of a prevention of all damage",
);

/// Why a filter outside a resolving instruction's set can't ask whom the source damaged.
const DAMAGED_PLAYERS: Malformed =
    Malformed::NotYet("the players dealt combat damage by this outside an instruction's set");

/// Why a filter outside a resolving instruction or a trigger's condition can't ask who attacks "that
/// player", the defending player, or the player with the most life
/// ([`Filter::attacks_a_player_an_ability_finds`]).
pub(in crate::check) const FOUND_BY_A_RESOLUTION: Malformed = Malformed::NotYet(
    "a creature attacking a player that only a resolution finds, outside its instructions",
);

/// Checks the players of [`Filter::AttackingPlayer`], whose readers compare the player attacked
/// with the filter's "you", with the player the Aura a static ability is on enchants, which the
/// card table admits only there (`vellum_kernel::filter::reads_players_of`), or, in the set of
/// objects an instruction or condition names, with "that player", the defending player, or the
/// player with the most life ([`Filter::attacks_a_player_an_ability_finds`]).
const fn attacked(players: &Players) -> Checked {
    if matches!(
        players,
        Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Enchanted
            | Players::ThatPlayer
            | Players::DefendingPlayer
            | Players::MostLife
            | Players::NotedInDraft(_)
    ) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "a creature attacking a player that only a resolution names",
        ))
    }
}

impl Scope<'_> {
    pub(in crate::check) const fn filters(self, filters: &[Filter]) -> Checked {
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.filter(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }

    const fn set_filters(self, filters: &[Filter]) -> Checked {
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.set_filter(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }

    /// Refuses a comparison with an amount where `filter`'s reader evaluates none: it would
    /// compare with X, usually 0.
    pub(in crate::check) const fn no_amount(filter: &Filter) -> Checked {
        match filter.reads_amount() {
            Some(amount) => Err(Malformed::StatValue(StatValue::Amount(amount))),
            None => Ok(()),
        }
    }

    /// Checks the filter of a set of objects that an ability names or reads. A resolution
    /// evaluates an amount in it, and the layers, which read a static ability's sets, evaluate
    /// none.
    pub(in crate::check) const fn named_set(self, filter: &Filter) -> Checked {
        if matches!(self.ability.kind(), crate::AbilityKind::Static)
            && let Err(malformed) = Self::no_amount(filter)
        {
            return Err(malformed);
        }
        Ok(())
    }

    /// Checks a filter whose reader doesn't pass the ability's source, as most don't.
    pub(in crate::check) const fn filter(self, filter: &Filter) -> Checked {
        if let Err(malformed) = self.named_set(filter) {
            return Err(malformed);
        }
        self.evaluated_filter(filter)
    }

    /// [`Scope::filter`] where the reader evaluates an amount even for a static ability, as that of
    /// the creatures that can't block an attacker does.
    pub(in crate::check) const fn evaluated_filter(self, filter: &Filter) -> Checked {
        if filter.reads_phased_out_with() {
            return Err(Malformed::NotYet(
                "what this phased out outside a target or the objects an ability names",
            ));
        }
        if filter.reads_mounted_by() {
            return Err(Malformed::NotYet(
                "what crewed or saddled this outside a target or the objects an ability names",
            ));
        }
        if filter.reads_block() {
            return Err(Malformed::NotYet(
                "what blocks a creature or is blocked by it where its reader names no creature",
            ));
        }
        // Such a reader may ask it of an object that has left, whose base P/T nothing keeps.
        if filter.reads_base_pt() {
            return Err(Malformed::NotYet(
                "a base power or toughness outside a trigger's subject, a target, a battlefield cost, or the objects an ability names",
            ));
        }
        self.sourced_filter(filter)
    }

    /// Checks a filter of a battlefield cost or sacrifice instruction, which only tests
    /// permanents currently on the battlefield (so base power and toughness are available),
    /// without passing the ability's source.
    pub(in crate::check) const fn battlefield_filter(self, filter: &Filter) -> Checked {
        if filter.reads_phased_out_with() {
            return Err(Malformed::NotYet(
                "what this phased out outside a target or the objects an ability names",
            ));
        }
        if filter.reads_mounted_by() {
            return Err(Malformed::NotYet(
                "what crewed or saddled this outside a target or the objects an ability names",
            ));
        }
        if filter.reads_block() {
            return Err(Malformed::NotYet(
                "what blocks a creature or is blocked by it where its reader names no creature",
            ));
        }
        if let Err(malformed) = Self::no_amount(filter) {
            return Err(malformed);
        }
        self.sourced_filter(filter)
    }

    /// Checks the permanents a [`Filter::SharesNameWithAnother`] compares names with, and those
    /// [`Filter::SharesCreatureTypeWith`], [`Filter::SharesColorWith`] and
    /// [`Filter::SharesLandTypeWith`] compare. The kernel reads them on the battlefield, with no
    /// resolution to name objects or evaluate an amount.
    const fn compared_names(self, other: &Filter) -> Checked {
        if other.needs_a_resolution()
            || other.compares_names()
            || other.chosen_values() > 0
            || other.stat_values() > 0
        {
            Err(Malformed::NotYet(
                "a name shared with a permanent that the resolution names or compares",
            ))
        } else {
            self.filter(other)
        }
    }

    /// Checks what a [`Filter::EquippedWith`] asks of an attached Equipment, which the kernel and
    /// the layers read with no resolution to name objects or evaluate an amount, what an
    /// [`Amount::WereAttached`] asks of each permanent attached to a creature about to die, and
    /// what a [`Filter::ControllerHasAtMost`] counts.
    pub(in crate::check) const fn attached_equipment(self, equipment: &Filter) -> Checked {
        if equipment.needs_a_resolution()
            || equipment.compares_names()
            || equipment.chosen_values() > 0
            || equipment.stat_values() > 0
        {
            Err(Malformed::NotYet(
                "an attached or counted permanent that the resolution names or compares",
            ))
        } else {
            self.filter(equipment)
        }
    }

    /// Checks what a permanent met this turn ([`Filter::DealtDamageByMatchingThisTurn`],
    /// [`Filter::BlockedOrBlockedByMatchingThisTurn`]), or what dealt its controller combat damage
    /// ([`Filter::ControlledByDealtCombatDamageBy`]). It is read as the damage is dealt or the
    /// blocks are declared, with no resolution and no value for X.
    const fn met(self, other: &Filter) -> Checked {
        if other.needs_a_resolution()
            || other.compares_names()
            || other.chosen_values() > 0
            || other.stat_values() > 0
        {
            Err(Malformed::NotYet(
                "an earlier source of damage or block that only a resolution could describe",
            ))
        } else {
            self.filter(other)
        }
    }

    /// [`Scope::filter`] where the reader passes the ability's source, which
    /// [`Filter::CrewedOrSaddledThisThisTurn`] asks about: a target, or the objects a resolving
    /// ability names. The players the source damaged
    /// ([`Players::DealtCombatDamageByThisThisTurn`]) are available to a resolution's scene and
    /// to the dedicated player target checked separately in [`Scope`].
    pub(in crate::check) const fn sourced_filter(self, filter: &Filter) -> Checked {
        self.sourced(filter, false)
    }

    /// [`Scope::sourced_filter`] for a target, whose reader can pass what the source is attached
    /// to in the source's place: "creature that's blocking equipped creature".
    pub(in crate::check) const fn sourced_target_filter(self, filter: &Filter) -> Checked {
        self.sourced(filter, true)
    }

    const fn sourced(self, filter: &Filter, target: bool) -> Checked {
        // What the target damaged is the effect's own to read: a rule change about it keeps the target.
        if filter.reads_damaged_players() && !filter.reads_damaged_by_carried() {
            return Err(DAMAGED_PLAYERS);
        }
        if filter.attacks_a_player_an_ability_finds() {
            return Err(FOUND_BY_A_RESOLUTION);
        }
        if filter.reads_controller_of_object() {
            return Err(Malformed::NotYet(
                "the permanents of an object's controller outside an instruction's set",
            ));
        }
        // The reader passes the source as X, so nothing else in the filter may read X.
        let host = target && filter.reads_block_of_another() && !filter.reads_block_beside_host();
        if (filter.reads_block_of_another() && !host)
            || (filter.reads_block() && (filter.stat_values() > 0 || filter.chosen_values() > 0))
            || (host
                && (filter.reads_carried_player()
                    || filter.reads_other_auras()
                    || filter.reads_mounted_by()))
        {
            return Err(Malformed::NotYet(
                "a block with another object, or beside a compared value, outside an instruction",
            ));
        }
        self.set_filter(filter)
    }

    /// Checks an `amount` that a filter compares a number of an object with, `value` of the
    /// filter: the comparisons that read one are the ones with a bound the object may reach, and
    /// "greater than" of a mana value, or of a power against a target's power or a count ("all
    /// creatures with power greater than the number of cards in your hand").
    const fn stat_amount(
        self,
        stat: Stat,
        cmp: Comparison,
        value: StatValue,
        amount: &Amount,
    ) -> Checked {
        match cmp {
            Comparison::Prime => Err(Malformed::StatValue(value)),
            Comparison::MoreThan => {
                if matches!(
                    (stat, amount),
                    (Stat::ManaValue, Amount::ManaValue(_))
                        | (
                            Stat::Power,
                            Amount::Power(Objects::Target(_)) | Amount::Count(_)
                        )
                ) {
                    self.amount(amount)
                } else {
                    Err(Malformed::StatValue(value))
                }
            }
            Comparison::Equal | Comparison::AtMost | Comparison::AtLeast | Comparison::LessThan => {
                self.amount(amount)
            }
        }
    }

    /// Checks `filter` as what a set of objects accepts ([`Objects::All`],
    /// [`Objects::Matching`]).
    pub(in crate::check) const fn set_filter(self, filter: &Filter) -> Checked {
        let chosen = filter.chosen_values();
        if self.casting() && chosen > 0 {
            return Err(Malformed::CastCondition);
        }
        if filter.chooses_no_characteristic() || (chosen > 0 && chosen + filter.stat_values() > 1) {
            return Err(Malformed::ChosenValues);
        }
        match filter {
            // A trigger's event filters are not checked here, so the one reader is not refused.
            Filter::AttackingAnotherPlayerThan(_) => Err(Malformed::NotYet(
                "attacking a different player outside \"and another creature attack different players\"",
            )),
            Filter::Whose(Players::DealtCombatDamageByThisThisTurn)
            | Filter::ChosenNumberIs([Stat::PowerParity]) => Ok(()),
            // Only a player target reads the life lost or the attacks, which the targets check allows
            // itself.
            Filter::Whose(
                Players::LostLifeThisTurn
                | Players::AttackedThisTurn
                | Players::Who(_, crate::Condition::DamageHistory(_))
                | Players::TargetOrController(_),
            )
            | Filter::Owned(
                Players::LostLifeThisTurn
                | Players::AttackedThisTurn
                | Players::TargetOrController(_),
            )
            | Filter::ProtectedBy(
                Players::LostLifeThisTurn
                | Players::AttackedThisTurn
                | Players::TargetOrController(_),
            ) => Err(Malformed::NotYet(
                "the players who lost life, attacked or were dealt damage by this other than as targets, and a target's controller",
            )),
            // No resolution finds the player for a static ability.
            Filter::Whose(Players::ControllerOf(_))
            | Filter::AttackingPlayer(
                Players::ThatPlayer | Players::DefendingPlayer | Players::MostLife | Players::NotedInDraft(_),
            ) if matches!(self.ability.kind(), crate::AbilityKind::Static) => {
                Err(FOUND_BY_A_RESOLUTION)
            }
            // The kernel reads these with no target or object to ask. A resolution reads only the
            // owner of a card for a targeted player ([`Filter::reads_target_player`]), or the
            // permanents controlled by an object's controller.
            Filter::Whose(Players::ModeChooser)
            | Filter::Owned(Players::ModeChooser)
            | Filter::AttachedToPlayer(Players::ModeChooser)
            | Filter::AttackingPlayer(Players::ModeChooser)
            | Filter::RingBearer(Players::ModeChooser)
            | Filter::ProtectedBy(Players::ModeChooser) => Err(Malformed::NotYet(
                "a filter on the opponent who chose the mode: name their permanents with \
                 `permanents_controlled_by`, and targets with `TargetSpec::controlled_by_mode_chooser`",
            )),
            Filter::Whose(Players::Target(_) | Players::OwnerOf(_))
            | Filter::ProtectedBy(
                Players::Target(_) | Players::ControllerOf(_) | Players::OwnerOf(_),
            )
            | Filter::Owned(Players::ControllerOf(_) | Players::OwnerOf(_)) => {
                Err(Malformed::NotYet(
                    "the permanents of a targeted player, or of an object's controller or owner",
                ))
            }
            Filter::Whose(players)
            | Filter::Owned(players)
            | Filter::ProtectedBy(players)
            | Filter::AttachedToPlayer(players) => self.players(players),
            // "Creatures attacking the last chosen player have menace.": the layers read the player
            // that the permanent with the ability chose.
            Filter::AttackingPlayer(players @ Players::Chosen)
                if matches!(self.ability.kind(), crate::AbilityKind::Static) =>
            {
                self.players(players)
            }
            Filter::AttackingPlayer(players) => both(attacked(players), self.players(players)),
            Filter::AttackingPlayerOrPlaneswalkers(Players::EachOpponent | Players::EachPlayer) => {
                if matches!(self.ability.kind(), crate::AbilityKind::Static) {
                    Err(Malformed::NotYet(
                        "a static ability of creatures attacking a player or their planeswalkers",
                    ))
                } else {
                    Ok(())
                }
            }
            // "You" is said with [`Filter::AttackingYouOrYourPlaneswalkers`].
            Filter::AttackingPlayerOrPlaneswalkers(_) => Err(Malformed::NotYet(
                "a creature attacking a player or their planeswalkers that only a resolution names",
            )),
            // The source is the one thing that a resolution alone knows.
            Filter::Past(_) if !matches!(self.ability.kind(), crate::AbilityKind::Static) => Ok(()),
            Filter::Not(filter) => self.set_filter(filter),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                if filter.stat_values() > 1 {
                    Err(Malformed::TwoStatValues)
                } else {
                    self.set_filters(filters)
                }
            }
            // Only a printed number: each other value is one a reader passes, and none passes it
            // beside the base powers and toughnesses the layers keep.
            Filter::Stat {
                stat: Stat::BasePower | Stat::BaseToughness,
                value:
                    value @ (StatValue::X
                    | StatValue::XPlus(_)
                    | StatValue::SourcePower
                    | StatValue::OwnPower
                    | StatValue::OwnCounters(_)
                    | StatValue::BasePower
                    | StatValue::ControllerGraveyardCount
                    | StatValue::Amount(_)),
                ..
            }
            | Filter::Stat {
                stat: Stat::ManaValue | Stat::Toughness | Stat::PowerPlusToughness,
                value: value @ StatValue::BasePower,
                ..
            }
            // Only a blocking trigger's matcher passes this number, and the filter it passes it
            // to is checked with the trigger instead.
            | Filter::Stat {
                value: value @ StatValue::TriggeringPower,
                ..
            } => Err(Malformed::StatValue(*value)),
            Filter::Stat {
                stat,
                cmp,
                value: value @ StatValue::Amount(amount),
            } => self.stat_amount(*stat, *cmp, *value, amount),
            Filter::Greatest(stat, _)
            | Filter::GreatestAmong(stat, ..)
            | Filter::Least(stat, ..)
            | Filter::GreatestOfController(stat, _)
            | Filter::LeastOfController(stat, _)
                if stat.is_of_a_filter_alone() =>
            {
                Err(Malformed::NotYet("the greatest or the least base power"))
            }
            Filter::GreatestAmong(
                _,
                _,
                Players::You | Players::EachOpponent | Players::EachPlayer,
            ) => Ok(()),
            Filter::GreatestAmong(..) => Err(Malformed::NotYet(
                "the greatest among the permanents of players other than you, your opponents and everyone",
            )),
            Filter::ChosenNumberIs(stats) if any_of_a_filter_alone(stats) => {
                Err(Malformed::NotYet("a base power equal to a chosen number"))
            }
            Filter::SameNameAs(objects)
            | Filter::SameNameAsSplicedOnto(objects)
            | Filter::SharesCardTypeWith(objects)
            | Filter::SharesCreatureTypeWithObjects(objects)
            | Filter::SharesColorWithObjects(objects)
            | Filter::SharesOneOf(_, objects)
            | Filter::OneOf(objects)
            | Filter::EnchantableByAll(objects)
            | Filter::CouldEnchant(objects)
            | Filter::AttachedTo(objects)
            | Filter::InCombatWith(_, objects)
            | Filter::AttackingSameAs(objects) => self.objects(objects),
            Filter::SharesColorWithActivationMana => Err(Malformed::NotYet(
                "the mana spent on an activation outside a shield against a chosen source",
            )),
            Filter::Past(fact) if fact.is_about_this() => Err(Malformed::NotYet(
                "what the ability's source damaged, or was damaged by, outside a set that a resolution finds",
            )),
            // Only the spell that made the ability trigger is read, on the stack or as it last was.
            Filter::CouldBeTargetedBy(spell @ crate::Objects::TriggeredOn) => self.objects(spell),
            Filter::CouldBeTargetedBy(_) => Err(Malformed::NotYet(
                "what a spell other than the one the ability triggered on could target",
            )),
            Filter::SharesNameWithAnother(other)
            | Filter::SharesCreatureTypeWith(other)
            | Filter::SharesColorWith(other)
            | Filter::SharesLandTypeWith(other) => self.compared_names(other),
            Filter::EquippedWith(inner)
            | Filter::ControllerControls(inner)
            | Filter::ControllerHasAtMost(_, inner) => self.attached_equipment(inner),
            Filter::DealtDamageByMatchingThisTurn(Filter::OneOf(
                crate::effect::Objects::AttachedTo,
            )) => Err(Malformed::NotYet(
                "a creature dealt damage by the host of this outside a \"dies\" trigger",
            )),
            // Answered by the target, so there has to be one.
            Filter::DealtDamageByMatchingThisTurn(Filter::OneOf(
                target @ crate::effect::Objects::Target(_),
            )) => self.objects(target),
            Filter::DealtDamageByMatchingThisTurn(other)
            | Filter::BlockedOrBlockedByMatchingThisTurn(other)
            | Filter::ControlledByDealtCombatDamageBy { sources: other, .. } => self.met(other),
            Filter::TargetedByAbilityOf(source) => {
                if of_ability_source(source) {
                    Ok(())
                } else {
                    Err(Malformed::NotYet(
                        "an ability's source by more than its name, types, subtypes and \"another\"",
                    ))
                }
            }
            // Only a reader that passes the source reads it ([`Scope::spell_filter`]).
            Filter::Targets { .. } => Err(Malformed::SpellTargets),
            Filter::SpellCastOrdinalThisTurn(
                CastNumber::InTurn(0)
                | CastNumber::ByCaster(0)
                | CastNumber::ByCasterPaidFrom(0, _)
                | CastNumber::ByCasterMatching(_)
                | CastNumber::ByCasterMatchingAtLeast(_)
                | CastNumber::InTurnMatching(_)
                | CastNumber::ByCasterAtLeast(_),
            ) => Err(Malformed::NotYet(
                "a spell by its number among those a filter accepts, or before the first of the turn",
            )),
            // Only amplify's entering choice, the cost of a spell and the matcher of a cast trigger
            // pass the source it compares with, and none checks its filter here.
            Filter::SharesCreatureTypeWithThis => Err(Malformed::NotYet(
                "a creature type shared with this outside amplify",
            )),
            // Only a target's reader passes the source ([`Scope::target_filter`]).
            Filter::EnchantedByAnother => Err(Malformed::NotYet(
                "a permanent with an Aura other than this attached to it outside a target",
            )),
            // Only a trigger's matcher passes the source that crewed.
            Filter::CrewedByThisThisTurn => Err(Malformed::NotYet(
                "a Vehicle crewed by this outside a trigger's subject",
            )),
            // Only the reader of a prevention passes the source whose band it is.
            Filter::BandedWithThis => Err(BANDED_ELSEWHERE),
            // Only the readers of a "dies" trigger and of a replacement of dying pass the source that
            // dealt the damage, and neither checks its filter here.
            Filter::DealtDamageByThisThisTurn => Err(Malformed::NotYet(
                "a creature dealt damage by this outside a \"dies\" trigger or replacement",
            )),
            Filter::Any
            | Filter::LastCardDrawnThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::OwnedByController
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingAlone
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::CastThisTurnByYou
            | Filter::RepresentedByCard
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_) | Filter::NameNotedInDraft(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph | Filter::HasProtection | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasCumulativeUpkeep
            | Filter::HasSuspend
            | Filter::CreatedWithThis
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::Past(_)
            | Filter::InZone(_) => Ok(()),
        }
    }
}

/// Whether a stat of `stats` is one only a [`Filter::Stat`] compares
/// ([`Stat::is_of_a_filter_alone`]).
const fn any_of_a_filter_alone(stats: &[Stat]) -> bool {
    let mut i = 0;
    while i < stats.len() {
        if stats[i].is_of_a_filter_alone() {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `filter` asks of an ability's source only what [`Filter::TargetedByAbilityOf`] can read
/// of one that has left.
const fn of_ability_source(filter: &Filter) -> bool {
    if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        let mut i = 0;
        while i < parts.len() {
            if !of_ability_source(&parts[i]) {
                return false;
            }
            i += 1;
        }
        true
    } else if let Filter::Not(Filter::OneOf(crate::effect::Objects::This)) = filter {
        true
    } else if let Filter::Not(part) = filter {
        of_ability_source(part)
    } else {
        matches!(
            filter,
            Filter::Any
                | Filter::Types(_)
                | Filter::SubtypeWord(_)
                | Filter::Named(_)
                | Filter::NameNotedInDraft(_)
        )
    }
}
