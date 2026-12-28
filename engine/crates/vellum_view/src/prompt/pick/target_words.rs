//! What a target prompt says of the one object picked, before its button confirms it.

use vellum_engine::card::TargetTone;
use vellum_engine::{Layout, SlotId as _, Zone, target_tone};
use vellum_messages::Msg;

use crate::prompt::held::Table;
use crate::script::{Arrow, Subject};

/// The question asked before a removal takes the viewer's own permanent (UI Conventions,
/// exception 7), naming the permanent where the viewer knows its name.
pub(super) fn own_target(name: Option<&str>) -> Msg {
    name.map_or_else(Msg::prompt_own_target_unnamed, Msg::prompt_own_target_title)
}

/// The title while a spell among those on the stack is the one picked, naming it where the
/// viewer knows its name.
pub(super) fn aimed(name: Option<&str>) -> Msg {
    name.map_or_else(Msg::prompt_aimed_unnamed, Msg::prompt_aimed_title)
}

/// The targets among `eligible` that have ward and are not the viewer's own (`friendly`):
/// permanents of an opponent with a ward ability, which this target would trigger
/// ([CR 702.21a]: "Ward [cost] means “Whenever this permanent becomes the target of a spell or
/// ability an opponent controls, counter that spell or ability unless that player pays
/// [cost].”"). Arena asks "Are You Sure?" before it takes one (`kQSea5k5YQs 9:41.5`).
///
/// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
pub(super) fn ward_targets<L: Layout>(
    table: &Table<'_, L>,
    eligible: &[Subject],
    friendly: &[Subject],
) -> Vec<Subject> {
    let s = table.shown;
    let ward = |slot: L::Slot| {
        s.object(slot).zone() == Zone::Battlefield
            && (s.abilities(table.t, slot)).any(|(_, ability)| ability.ward_cost().is_some())
            && !vellum_engine::ward_never_triggers(s, table.t, slot)
    };
    (eligible.iter().copied())
        .filter(|on| !friendly.contains(on))
        .filter(|on| match *on {
            Subject::Object { slot } => L::Slot::from_num(slot.0).is_some_and(ward),
            Subject::Ability { .. } | Subject::Player { .. } => false,
        })
        .collect()
}

/// The tone of the live targeting arrow while picking a target on `table`: red for harmful
/// effects, green for buffs and beneficial effects, or `None` for neutral/unknown effects.
pub(super) fn aim_arrow<L: Layout>(table: &Table<'_, L>) -> Option<Arrow> {
    match target_tone(table.shown, table.t)? {
        TargetTone::Beneficial => Some(Arrow::FriendlyTarget),
        TargetTone::Harmful => Some(Arrow::HostileTarget),
    }
}

/// Whether the top stack entry is a triggered "you may ... target ..." ability whose Decline
/// picks a legal target to put the ability on the stack and records `No` for its resolution.
pub(super) fn may_target<L: Layout>(
    table: &Table<'_, L>,
    counted: bool,
    retarget: bool,
    least: u16,
    most: u16,
) -> bool {
    !counted
        && !retarget
        && least == 1
        && most == 1
        && (table.s.stack().last())
            .and_then(|e| e.ability_in(table.t))
            .is_some_and(|a| {
                a.declined_at_targets().is_some()
                    && !crate::protocol::optional::returns_permanent(a)
            })
}

/// The words of the button that names no target: the decline of an ability that may be turned down
/// once it is on the stack ([`may_target`]), or `asked`, the prompt's own.
pub(super) fn decline(may_target: bool, asked: &Msg) -> Msg {
    if may_target {
        Msg::prompt_decline()
    } else {
        asked.clone()
    }
}
