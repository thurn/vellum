//! Which opponent the phone pager shows (docs/vellum-3d.md, "The phone pager"). In a game of
//! more than two players, a phone shows the viewer's board on the bottom half of the window and
//! one opponent's board, the *focused* opponent's, on the top half, with a strip of badges for
//! every opponent above it. The player changes focus by tapping a badge or swiping across the top
//! half. Focus also moves by itself:
//!
//! - when an opponent begins their turn, to that opponent;
//! - when an opponent declares attackers against the viewer or the viewer's planeswalkers, to
//!   the attacker;
//! - when an opponent puts a spell or ability on the stack that targets the viewer or one of the
//!   viewer's objects, to its controller;
//! - when the viewer begins choosing another player's blocks, to that player's creatures;
//! - when the viewer begins a choice of permanents that are all one opponent's, to that
//!   opponent, as where each player chooses among what the player to their left controls.
//!
//! Apart from those last two, it does not move by itself while the viewer is answering a
//! prompt other than priority, and a focus the player chose by hand holds until the next turn
//! or one of those two choices begins.

use vellum_protocol::PlayerView;
use vellum_protocol::protocol::{
    Candidate, Combat, Kind, ObjectView, Side, StackItem, Status, TargetRef, ZoneName,
};

/// The focused opponent, and whether the player chose them by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Focus {
    /// The opponent whose board the top half shows.
    pub side: Side,
    /// The turn in which the player chose `side` by hand: focus does not follow the game
    /// until a later turn begins. None while focus follows the game.
    chosen_in: Option<u16>,
}

impl Default for Focus {
    fn default() -> Self {
        Self {
            side: Side::OPPONENT,
            chosen_in: None,
        }
    }
}

impl Focus {
    /// Focuses `side` by hand in turn `turn`, which holds until a later turn begins. Returns
    /// whether the focus changed.
    pub fn choose(&mut self, side: Side, turn: u16) -> bool {
        let changed = self.side != side;
        self.side = side;
        self.chosen_in = Some(turn);
        changed
    }

    /// Whether the player chose the focus by hand and it still holds.
    #[must_use]
    pub fn chosen(&self) -> bool {
        self.chosen_in.is_some()
    }

    /// Follows the game from `before`, the view the table showed last, to `view`, as the module
    /// comment says. Returns whether the focus changed.
    pub fn follow(&mut self, before: Option<&PlayerView>, view: &PlayerView) -> bool {
        let seats = view.players.sides().count();
        let was = self.side;
        if self.side.index() >= seats || self.side == Side::YOU {
            self.side = Side::OPPONENT;
        }
        let turn_began = before.is_none_or(|before| before.turn.number != view.turn.number);
        if turn_began && self.chosen_in.is_some_and(|turn| turn < view.turn.number) {
            self.chosen_in = None;
        }
        if let Some(defender) = choosing_blocks_for(view)
            && defender.index() < seats
            && before.and_then(choosing_blocks_for) != Some(defender)
        {
            self.side = defender;
            self.chosen_in = None;
            return self.side != was;
        }
        if let Some(chosen_from) = choosing_permanents_of(view)
            && chosen_from.index() < seats
            && before.and_then(choosing_permanents_of) != Some(chosen_from)
        {
            self.side = chosen_from;
            self.chosen_in = None;
            return self.side != was;
        }
        let answering = before.is_some_and(|before| match &before.status {
            Status::Deciding { decision } => decision.kind != Kind::Priority,
            _ => false,
        });
        if self.chosen_in.is_some() || answering {
            return self.side != was;
        }
        let mut to = None;
        if turn_began && view.turn.active != Side::YOU {
            to = Some(view.turn.active);
        }
        if let Some(attacker) = new_attacker(before, view) {
            to = Some(attacker);
        }
        if let Some(caster) = new_aim_at_viewer(before, view) {
            to = Some(caster);
        }
        if let Some(side) = to.filter(|side| *side != Side::YOU && side.index() < seats) {
            self.side = side;
        }
        self.side != was
    }
}

/// The defending player whose creatures the viewer is being asked to assign.
fn choosing_blocks_for(view: &PlayerView) -> Option<Side> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    match decision.kind {
        Kind::Blocker | Kind::BlockTarget => decision.acting_for,
        _ => None,
    }
}

/// The opponent whose permanents are all that the viewer is being asked to choose among.
fn choosing_permanents_of(view: &PlayerView) -> Option<Side> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    if decision.kind != Kind::ChooseObject {
        return None;
    }
    let mut sides = decision.candidates.iter().map(|candidate| {
        let Candidate::Object { slot } = candidate.option else {
            return None;
        };
        view.objects
            .iter()
            .find(|object| object.slot == slot && object.zone == ZoneName::Battlefield)
            .map(ObjectView::table_side)
    });
    let first = sides.next()??;
    (first != Side::YOU && sides.all(|side| side == Some(first))).then_some(first)
}

/// The controller of a creature that attacks the viewer, one of the viewer's planeswalkers or a
/// battle the viewer protects in `view` but did not in `before`. A creature attacking no
/// planeswalker or battle attacks a player: the one its record names in a game of more than two
/// players, and the viewer at a table of two. While attackers are declared, one view may show a
/// creature attacking another player and the next the same creature attacking the viewer, so a
/// creature that attacked someone else in `before` still counts as new.
fn new_attacker(before: Option<&PlayerView>, view: &PlayerView) -> Option<Side> {
    let attacked_before = |object: &ObjectView| {
        before.is_some_and(|before| {
            before
                .objects
                .iter()
                .any(|was| was.slot == object.slot && attacks_viewer(before, was))
        })
    };
    view.objects
        .iter()
        .filter(|object| object.controller != Side::YOU && attacks_viewer(view, object))
        .find(|object| !attacked_before(object))
        .map(|object| object.controller)
}

/// Whether `object` is on the battlefield in `view`, attacking the viewer, one of the viewer's
/// planeswalkers or a battle the viewer protects.
fn attacks_viewer(view: &PlayerView, object: &ObjectView) -> bool {
    if object.zone != ZoneName::Battlefield {
        return false;
    }
    match object.combat {
        Some(Combat::Attacking {
            planeswalker: Some(walker),
            ..
        }) => view
            .objects
            .iter()
            .any(|other| other.slot == walker && other.table_side() == Side::YOU),
        // In a game of more than two players the record names the player attacked.
        Some(Combat::Attacking {
            player: Some(player),
            ..
        }) => player == Side::YOU,
        Some(Combat::Attacking { .. }) => true,
        _ => false,
    }
}

/// The controller of the top stack item in `view`, if an opponent controls it and it now aims
/// at the viewer or one of the viewer's objects where `before` held no such item at that place
/// on the stack. A spell or ability is put on the stack before its targets are chosen, so a
/// later view that only fills in its targets still counts as new. A different item that takes
/// the place of one already aimed at the viewer, in one view, is not noticed.
fn new_aim_at_viewer(before: Option<&PlayerView>, view: &PlayerView) -> Option<Side> {
    let top = view.stack.len().checked_sub(1)?;
    let controller = aim_at_viewer(view, &view.stack[top])?;
    let aimed_before = before
        .and_then(|before| Some(aim_at_viewer(before, before.stack.get(top)?)))
        .flatten()
        .is_some();
    (!aimed_before).then_some(controller)
}

/// The controller of `item` in `view`, if an opponent controls it and it targets the viewer or
/// one of the viewer's objects.
fn aim_at_viewer(view: &PlayerView, item: &StackItem) -> Option<Side> {
    let (controller, targets) = match item {
        StackItem::Spell { slot, targets, .. } => {
            let spell = view.objects.iter().find(|object| object.slot == *slot)?;
            (spell.controller, targets)
        }
        StackItem::Ability {
            controller,
            targets,
            ..
        } => (*controller, targets),
    };
    let yours = |target: &TargetRef| match target {
        TargetRef::Player { player } => *player == Side::YOU,
        TargetRef::Object { slot } => view
            .objects
            .iter()
            .any(|object| object.slot == *slot && object.controller == Side::YOU),
        TargetRef::Ability { .. } => false,
    };
    (controller != Side::YOU && targets.iter().any(yours)).then_some(controller)
}
