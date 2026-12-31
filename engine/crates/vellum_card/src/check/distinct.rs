//! "Another target" among an ability's targets ([`TargetSpec::distinct`]) and "another target"
//! of a permanent's ability ([`TargetSpec::other`]): where each may be said. Also where a spec
//! may say that its targets differ ([`TargetSpec::different`]) or number exactly X
//! ([`TargetSpec::exactly_x`]).

use super::{Checked, Malformed};
use crate::ability::{Ability, AbilityKind};
use crate::definition::Face;
use crate::effect::{Amount, Quality};
use crate::filter::Filter;
use crate::target::{PerPlayer, TargetKind, TargetSpec};
use crate::trigger::{Subject, TriggerEvent};
use crate::{CastingOption, ChosenKind, Removed};

/// The most specs one ability or mode may link by distinctness, so that the rules check
/// whether they can all be filled over at most thirty-two subsets of them. Rogues' Gallery
/// links five, one for each color.
pub const MOST_LINKED: usize = 5;

/// One target of each player's ([`TargetSpec::one_each`]) where the rules count targets by the
/// number the spec prints.
const ONE_EACH: Malformed =
    Malformed::NotYet("one target for each player in a mode or beside another target");

/// Whether the target specs of `ability`, or of each of its modes, say "another target" only
/// where it can mean something: never `distinct` on the first spec, never more than
/// [`MOST_LINKED`] specs linked by it, and never `other` on a spell, which has no source to
/// exclude.
pub(super) const fn ability(ability: &Ability) -> Checked {
    let spell = matches!(ability.kind(), AbilityKind::Spell);
    if let Some(modal) = ability.modes() {
        // The modes are chosen before X, so each mode of a spell may ask for X targets (see CR
        // 601.2b). Modes that each have a cost are offered without looking for an X.
        let x = spell && !modal.has_mode_costs();
        let mut i = 0;
        while i < modal.modes.len() {
            // A list of modes counts its targets before any are chosen, and this counts players.
            let mut j = 0;
            while j < modal.modes[i].targets.len() {
                if modal.modes[i].targets[j].controlled_by_mode_chooser
                    && !(spell && ability.is_mode_chosen_by_opponent())
                {
                    return Err(MODE_CHOOSER);
                }
                if modal.modes[i].targets[j].one_each() {
                    return Err(ONE_EACH);
                }
                // A mode's targets are paired only where one is "another target".
                let spec = &modal.modes[i].targets[j];
                if spec.controlled_by_target.is_some() && !spec.distinct && !spec.optional {
                    return Err(Malformed::NotYet(
                        "a required target of that player's in a mode",
                    ));
                }
                if spec.controlled_by_target.is_some() && up_to_several_permanents(spec) {
                    return Err(Malformed::NotYet(
                        "several targets of that player's in a mode",
                    ));
                }
                // The specs of all the chosen modes are numbered in one list, and this names a
                // spec by its place in its own mode.
                if modal.modes[i].targets[j]
                    .controlled_by_opponent_of_target
                    .is_some()
                {
                    return Err(Malformed::NotYet(
                        "a target that another player's opponents control in a mode",
                    ));
                }
                if modal.modes[i].targets[j].shares_card_type_with.is_some() {
                    return Err(Malformed::NotYet(
                        "a target that shares a card type with another in a mode",
                    ));
                }
                if modal.modes[i].targets[j]
                    .blocked_this_turn_by_target
                    .is_some()
                {
                    return Err(Malformed::NotYet(
                        "a target that another target blocked in a mode",
                    ));
                }
                if modal.modes[i].targets[j].at_most_target.is_some() {
                    return Err(Malformed::NotYet(
                        "a target compared with a number of another in a mode",
                    ));
                }
                j += 1;
            }
            // Whether a mode can be chosen is asked before anybody is named to choose it.
            let mut j = 0;
            while j < modal.modes[i].targets.len() {
                let spec = &modal.modes[i].targets[j];
                if spec.controlled_by_mode_chooser
                    && !(spec.optional
                        && spec.required() == 0
                        && matches!(spec.kind, TargetKind::Permanent))
                {
                    return Err(MODE_CHOOSER);
                }
                j += 1;
            }
            // The last known information of a spell keeps its modes or a chosen type.
            if spell && chosen_values(modal.modes[i].targets) > 0 {
                return Err(CHOSEN_VALUE);
            }
            if let Err(malformed) = specs(modal.modes[i].targets, spell, x) {
                return Err(malformed);
            }
            i += 1;
        }
        return Ok(());
    }
    // An activated ability announces an X in its mana cost as a spell does ({X}{B}{B}), or in a
    // part paid with X objects ("Sacrifice X other creatures") or X counters of its own permanent
    // ("Remove X ki counters from this creature"), before its targets are chosen (see CR 601.2b). A permanent's own enters ability has the X of the spell that became it
    // (CR 107.3m).
    let x = spell
        || (matches!(ability.kind(), AbilityKind::Activated)
            && (ability.cost().mana.x > 0
                || ability.cost().exactly_x().is_some()
                || matches!(ability.cost().removes_counted(), Some((_, Removed::X)))))
        || match ability.trigger() {
            Some(trigger) => {
                matches!(trigger.event, TriggerEvent::Enters)
                    && matches!(trigger.subject, Subject::This)
                    && trigger.alternative.is_none()
            }
            None => false,
        };
    if spell && !chosen_types(ability.targets()) {
        return Err(CHOSEN_VALUE);
    }
    let mut i = 0;
    while i < ability.targets().len() {
        if ability.targets()[i].controlled_by_mode_chooser {
            return Err(MODE_CHOOSER);
        }
        i += 1;
    }
    specs(ability.targets(), spell, x)
}

/// Why a target can't be one that the opponent who chose the mode controls
/// ([`TargetSpec::controlled_by_mode_chooser`]).
const MODE_CHOOSER: Malformed = Malformed::NotYet(
    "a target of the opponent who chose the mode, other than \"up to\" some permanents in a mode of a spell",
);

/// Why a spell's targets can't have some value its caster chooses.
const CHOSEN_VALUE: Malformed = Malformed::NotYet(
    "a value chosen as a spell is cast other than one creature type for its targets",
);

/// Whether the targets of a spell say "of the creature type of your choice" only where its caster
/// can choose it: one creature type, for one instance of the word "target".
const fn chosen_types(targets: &[TargetSpec]) -> bool {
    let mut i = 0;
    while i < targets.len() {
        if targets[i].filter.chosen_values() > 0
            && !matches!(
                targets[i].filter.chosen_kind(),
                Some(ChosenKind::CreatureType)
            )
        {
            return false;
        }
        i += 1;
    }
    chosen_values(targets) <= 1
}

/// How many values the filters of `targets` read that someone chose.
const fn chosen_values(targets: &[TargetSpec]) -> usize {
    let mut values = 0;
    let mut i = 0;
    while i < targets.len() {
        values += targets[i].filter.chosen_values();
        i += 1;
    }
    values
}

/// Whether "another target for each time this spell was kicked" ([`TargetSpec::counts_kicks`])
/// is said only where the rules read it: as the only target of a spell with multikicker, whose
/// payments are announced before its targets.
pub(super) const fn kicked_targets(face: &Face, ability: &Ability) -> Checked {
    let mut multikicker = false;
    let mut i = 0;
    while i < face.casting.len() {
        multikicker |= matches!(face.casting[i], CastingOption::Multikicker(_));
        i += 1;
    }
    // So are the payments of costs that no keyword names, of which the spell lists two.
    let allowed = matches!(ability.kind(), AbilityKind::Spell);
    let (kicks, payments) = (
        allowed && multikicker,
        allowed && face.repeated_costs() == 2,
    );
    if let Some(modal) = ability.modes() {
        let mut mode = 0;
        while mode < modal.modes.len() {
            let targets = modal.modes[mode].targets;
            if any_counts_kicks(targets) || any_counts_payments(targets) {
                return Err(KICKED_TARGETS);
            }
            mode += 1;
        }
        return Ok(());
    }
    let targets = ability.targets();
    if (any_counts_kicks(targets) && !(kicks && targets.len() == 1))
        || (any_counts_payments(targets) && !(payments && targets.len() == 1))
    {
        return Err(KICKED_TARGETS);
    }
    Ok(())
}

const KICKED_TARGETS: Malformed = Malformed::NotYet(
    "a target for each kick or payment anywhere but as the only target of a spell with multikicker or two repeated costs",
);

const fn any_counts_payments(targets: &[TargetSpec]) -> bool {
    let mut i = 0;
    while i < targets.len() {
        if targets[i].counts_payments() {
            return true;
        }
        i += 1;
    }
    false
}

const fn any_counts_kicks(targets: &[TargetSpec]) -> bool {
    let mut i = 0;
    while i < targets.len() {
        if targets[i].counts_kicks() {
            return true;
        }
        i += 1;
    }
    false
}

/// [`ability`] for one list of specs: an ability's own, or one mode's. With `x`, they are a
/// spell's own or one of its modes', those of an activated ability whose cost has {X} or a part
/// paid with X objects or X counters, or those of "When this enters", so the X may say how many there are ([`TargetSpec::exactly_x`]).
const fn specs(targets: &[TargetSpec], spell: bool, x: bool) -> Checked {
    let mut i = 0;
    while i < targets.len() {
        if targets[i].exactly_x && !x {
            return Err(Malformed::ExactlyX);
        }
        // The number of players says how many targets "for each player" takes, which the count
        // of targets that linked specs need together does not read.
        if targets[i].distinct {
            let mut j = 0;
            while j < targets.len() {
                if targets[j].one_each() {
                    return Err(ONE_EACH);
                }
                j += 1;
            }
        }
        // Each object has one power and one mana value, and its names are compared as one value.
        match targets[i].different {
            None => {}
            // Two objects with a third's power or mana value have each other's, so X targets can
            // be chosen in any order whenever there are X values to choose from.
            Some(Quality::Power | Quality::ManaValue)
                if targets[i].exactly_x && !matches!(targets[i].kind, TargetKind::Player) => {}
            // Names have no such order: an object may have two of them (see CR 709.4c).
            // A card may have several card types, of which it takes one that no other takes.
            Some(Quality::Name | Quality::Power | Quality::ManaValue | Quality::CardType)
                if targets[i].several()
                    && !targets[i].exactly_x
                    && targets[i].required() == 0
                    && !matches!(targets[i].kind, TargetKind::Player) => {}
            // Each permanent has one controller. A fixed number of targets is offered only
            // where that many players control one.
            Some(Quality::Controller)
                if matches!(targets[i].kind, TargetKind::Permanent)
                    && !targets[i].exactly_x
                    && (targets[i].several() && targets[i].required() == 0
                        || targets[i].count >= 2 && !targets[i].optional) => {}
            Some(_) => return Err(Malformed::Different),
        }
        // Only a spell has costs paid as it was cast: a triggered ability that asks says so of
        // itself as a whole ([`Ability::only_if`]).
        // One target cannot need a cost both paid and not paid.
        let (paid, unpaid) = (targets[i].if_paid, targets[i].unless_paid);
        if ((paid.is_some() || unpaid.is_some()) && !spell) || (paid.is_some() && unpaid.is_some())
        {
            return Err(Malformed::PaidTarget);
        }
        if spell && targets[i].other {
            return Err(Malformed::OtherOnSpell);
        }
        // "Attached to that creature" names a permanent an earlier target chose.
        if let Some(of) = targets[i].attached_to_target
            && !((of as usize) < i
                && matches!(targets[i].kind, TargetKind::Permanent)
                && matches!(targets[of as usize].kind, TargetKind::Permanent))
        {
            return Err(Malformed::TargetsTogether);
        }
        // "That player controls" names the one player an earlier target chose, or the
        // controller of the one permanent it chose, for one permanent or for up to some number of
        // them. A required one that is not "another" may be the earlier target's permanent again.
        if let Some(of) = targets[i].controlled_by_target
            && !((of as usize) < i
                && (one_permanent(&targets[i])
                    || up_to_one_permanent(&targets[i])
                    || up_to_several_permanents(&targets[i]))
                && names_one_player(&targets[of as usize]))
        {
            return Err(Malformed::TargetsTogether);
        }
        if let Err(malformed) = opposing(targets, i) {
            return Err(malformed);
        }
        // "That shares a card type with it" and "with equal or lesser mana value" name the one
        // permanent an earlier target chose, for one other permanent.
        let compares =
            targets[i].shares_card_type_with.is_some() || targets[i].at_most_target.is_some();
        if compares
            && let Some(of) = targets[i].follows()
            && !((of as usize) < i
                && targets[i].distinct
                && !links_twice(&targets[i])
                && one_permanent(&targets[i])
                && one_permanent(&targets[of as usize]))
        {
            return Err(Malformed::TargetsTogether);
        }
        // "That target Wall blocked this turn" names the one permanent an earlier target chose.
        if let Some(of) = targets[i].blocked_this_turn_by_target
            && !((of as usize) < i
                && !links_twice(&targets[i])
                && one_permanent(&targets[i])
                && one_permanent(&targets[of as usize]))
        {
            return Err(Malformed::TargetsTogether);
        }
        if !together(&targets[i]) || compares_card_types(&targets[i].filter) {
            return Err(Malformed::TargetsTogether);
        }
        if targets[i].distinct {
            if i == 0 {
                return Err(Malformed::DistinctFirst);
            }
            if i >= MOST_LINKED {
                return Err(Malformed::TooManyDistinct);
            }
        }
        i += 1;
    }
    Ok(())
}

/// Whether `filter` asks for a card type shared with named objects, which only the instructions
/// and conditions of a resolution give a filter to compare with. In a target's filter it would
/// accept nothing.
const fn compares_card_types(filter: &Filter) -> bool {
    if let Filter::Not(inner) = filter {
        return compares_card_types(inner);
    }
    if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        let mut i = 0;
        while i < filters.len() {
            if compares_card_types(&filters[i]) {
                return true;
            }
            i += 1;
        }
    }
    matches!(filter, Filter::SharesCardTypeWith(_))
}

/// "Their opponents control" ([`TargetSpec::controlled_by_opponent_of_target`]) of the spec at
/// `i` names the one player an earlier target chose. That player is offered whether or not their
/// opponents control a permanent, so none may be required.
const fn opposing(targets: &[TargetSpec], i: usize) -> Checked {
    let Some(of) = targets[i].controlled_by_opponent_of_target else {
        return Ok(());
    };
    let of = of as usize;
    if !(of < i
        && matches!(targets[i].kind, TargetKind::Permanent)
        && matches!(targets[of].kind, TargetKind::Player)
        && names_one_player(&targets[of]))
    {
        return Err(Malformed::TargetsTogether);
    }
    if targets[i].required() > 0 {
        return Err(Malformed::NotYet(
            "a required target that another player's opponents control",
        ));
    }
    Ok(())
}

/// Whether `spec` is compared with an earlier target in two ways of which [`TargetSpec::follows`]
/// says one: whose it is, its card types, its mana value and what blocked it.
const fn links_twice(spec: &TargetSpec) -> bool {
    spec.controlled_by_target.is_some() as u8
        + spec.shares_card_type_with.is_some() as u8
        + spec.at_most_target.is_some() as u8
        + spec.blocked_this_turn_by_target.is_some() as u8
        + spec.owned_by_controller_of_target.is_some() as u8
        > 1
}

/// Whether `spec` asks for exactly one target permanent.
const fn one_permanent(spec: &TargetSpec) -> bool {
    matches!(spec.kind, TargetKind::Permanent) && spec.count == 1 && !spec.optional
}

/// Whether `spec` asks for up to one target permanent.
const fn up_to_one_permanent(spec: &TargetSpec) -> bool {
    matches!(spec.kind, TargetKind::Permanent) && spec.count == 1 && spec.required() == 0
}

/// Whether `spec` asks for up to several target permanents that are compared with no other
/// target but the one that says whose they are.
const fn up_to_several_permanents(spec: &TargetSpec) -> bool {
    matches!(spec.kind, TargetKind::Permanent)
        && spec.count > 1
        && spec.optional
        && spec.required() == 0
        && !spec.distinct
        && !spec.exactly_x
        && !spec.same_owner
        && matches!(spec.per, PerPlayer::No)
        && spec.attached_to_target.is_none()
        && spec.different.is_none()
        && spec.sharing.is_none()
        && spec.total.is_none()
        && spec.same_value.is_none()
}

/// Whether `spec` asks for exactly one target that is a player or a permanent, whose controller
/// is a player.
const fn names_one_player(spec: &TargetSpec) -> bool {
    matches!(
        spec.kind,
        TargetKind::Permanent
            | TargetKind::Player
            | TargetKind::PermanentOrPlayer
            | TargetKind::PermanentOrOpponent
            | TargetKind::DamagedPermanentOrPlayer
    ) && spec.count == 1
        && !spec.optional
}

/// Whether the rules can compare the targets of `spec` with each other as it asks
/// ([`Malformed::TargetsTogether`]).
const fn together(spec: &TargetSpec) -> bool {
    let shares = match spec.sharing {
        None => true,
        Some(Quality::CreatureType) => {
            matches!(spec.kind, TargetKind::Permanent | TargetKind::GraveyardCard)
                && spec.count > 1
                && !spec.optional
        }
        Some(Quality::Controller | Quality::PermanentType | Quality::CardType) => {
            matches!(spec.kind, TargetKind::Permanent) && spec.count > 1 && !spec.optional
        }
        Some(
            Quality::BasicLandType
            | Quality::Color
            | Quality::Power
            | Quality::Name
            | Quality::CounterKind
            | Quality::ColorPair
            | Quality::ManaValue
            | Quality::ManaCost
            | Quality::PlaneswalkerType,
        ) => false,
    };
    let differs = !spec.no_shared_type
        || matches!(spec.kind, TargetKind::Permanent)
            && spec.count == 2
            && !spec.optional
            && spec.sharing.is_none()
            && spec.total.is_none();
    let totals = match spec.total {
        None => true,
        Some((_, amount)) => {
            matches!(spec.kind, TargetKind::Permanent | TargetKind::GraveyardCard)
                && spec.optional
                && spec.minimum == 0
                && matches!(amount, Amount::Fixed(_) | Amount::X | Amount::Carried)
        }
    };
    let equals = spec.same_value.is_none()
        || matches!(spec.kind, TargetKind::Permanent)
            && spec.count > 1
            && spec.sharing.is_none()
            && spec.total.is_none()
            && !spec.no_shared_type;
    shares && differs && totals && equals
}
