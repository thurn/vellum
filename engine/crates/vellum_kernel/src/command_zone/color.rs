//! The color a player chooses for their commander before the game begins, as Clara Oswald's "If
//! Clara Oswald is your commander, choose a color before the game begins. Clara Oswald is the
//! chosen color." has them do ([`vellum_card::Ability::choose_commander_color`]).
//!
//! The choice is kept beside the commander's casts, so it stays with that card as it changes
//! zones, and no copy of the commander has it. Only a game with such a card
//! ([`Capability::ChoosesCommanderColor`]) reads it for an object's colors.
//!
//! Implements: CR 607.2p, CR 903.4b, CR 903.4f

use vellum_card::Colors;

use super::{COMMANDERS, CommandStore, CommandZone};
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// What a table knows of its commanders' colors, by seat ([`GameTable::commander_identity`],
/// [`GameTable::commander_color_choices`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct CommanderColors {
    /// Each seat's color identity, before any color is chosen.
    pub(crate) identities: Vec<Colors>,
    /// The colors each seat may choose for a commander that asks. A seat past the end may choose
    /// any.
    choices: Vec<Colors>,
}

impl GameTable {
    /// Has each seat choose the color of a commander that asks for one among `choices`, by seat:
    /// those for which its deck is legal, which the caller knows, since a definition doesn't hold
    /// a card's color identity. Without this call a seat may choose any color.
    pub fn limit_commander_colors(&mut self, choices: Vec<Colors>) {
        self.commander_colors.choices = choices;
    }

    /// The colors `player` may choose for a commander that asks for one ([CR 903.4b]): "that
    /// choice applies during deck construction", so it is one that lets the deck hold its cards.
    ///
    /// [CR 903.4b]: https://yawgatog.com/resources/magic-rules/#R9034b
    pub fn commander_color_choices(&self, player: Seat) -> Colors {
        (self.commander_colors.choices.get(player.index())).map_or(Colors::ALL, |&choices| choices)
    }
}

impl<L: Layout> CommandZone<L> {
    /// Whether any player chose a color for a commander.
    pub(super) fn has_chosen_colors(&self) -> bool {
        self.colors
            .iter()
            .any(|&colors| colors != [Colors::NONE; COMMANDERS])
    }
}

impl<L: Layout> State<L> {
    /// The color identity of `player`'s commanders as a bit per color: the one their deck was built
    /// with ([`GameTable::commander_identity`]) and the color they chose for a commander before
    /// the game began ([CR 903.4b]): "That choice affects the commander's color identity."
    ///
    /// [CR 903.4b]: https://yawgatog.com/resources/magic-rules/#R9034b
    #[cold]
    #[inline(never)]
    pub fn commander_identity(&self, t: &GameTable, player: Seat) -> u8 {
        let chosen = self.command.get().map_or(Colors::NONE, |c| {
            (c.colors[player.index()].iter()).fold(Colors::NONE, |all, &color| all.union(color))
        });
        t.commander_identity(player) | chosen.0
    }

    /// The colors outside the color identity of `player`'s commanders, and none for a player
    /// with no commander, whose identity is undefined ([CR 903.4f]): "That part of the ability
    /// won't do anything."
    ///
    /// [CR 903.4f]: https://yawgatog.com/resources/magic-rules/#R9034f
    #[cold]
    #[inline(never)]
    pub fn colors_outside_commander_identity(&self, t: &GameTable, player: Seat) -> Colors {
        if t.commander::<L::Card>(player).len() == 0 {
            return Colors::NONE;
        }
        Colors::ALL.minus(Colors(self.commander_identity(t, player)))
    }

    /// The color the player it was dealt to chose for the commander in `slot`: none for a commander
    /// that asks for none, or not yet, and for an object that is no commander, such as a copy of
    /// one ([CR 607.2p]): "The second ability refers only to the choice made as a result of the
    /// first ability and continues to refer to that choice as the object changes zones during the
    /// game."
    ///
    /// [CR 607.2p]: https://yawgatog.com/resources/magic-rules/#R6072p
    pub fn chosen_commander_color(&self, slot: L::Slot) -> Colors {
        match (self.command.get(), self.commander_place(slot)) {
            (Some(c), Some((owner, place))) => c.colors[owner.index()][place],
            _ => Colors::NONE,
        }
    }

    /// The first of `player`'s commanders that asks for a color before the game begins and has none
    /// chosen, in the order their deck lists them.
    #[cold]
    #[inline(never)]
    pub fn commander_without_color(&self, t: &GameTable, player: Seat) -> Option<L::Slot> {
        self.commanders_of(player).iter().find(|&slot| {
            self.chosen_commander_color(slot) == Colors::NONE
                && (self.definition(slot).face(t).abilities.iter())
                    .any(vellum_card::Ability::chooses_commander_color)
        })
    }

    /// Records `color` as the one chosen for the commander in `slot` before the game begins.
    /// Nothing for an object that is no commander.
    #[cold]
    #[inline(never)]
    pub fn choose_commander_color(&mut self, slot: L::Slot, color: Colors) {
        let Some((owner, place)) = self.commander_place(slot) else {
            return;
        };
        if let Some(c) = self.command.get_mut() {
            c.colors[owner.index()][place] = color;
        }
        self.flags.derived_dirty = true;
    }

    /// Takes over the colors chosen in `from`, the game that restarts into this one or that this
    /// one is a subgame of: the choice was made as the deck was built, so no one chooses again.
    pub(crate) fn keep_commander_colors(&mut self, from: &Self) {
        if let Some(chosen) = from.command.get()
            && chosen.has_chosen_colors()
            && let Some(c) = self.command.get_mut()
        {
            c.colors = chosen.colors.clone();
        }
    }

    /// The color the object in `slot` is by "[this] is the chosen color", which defines its colors
    /// in every zone (see [CR 604.3]): "Characteristic-defining abilities function in all zones." None
    /// unless the object has the ability now, so not while the commander is face down or a copy of
    /// something else, and none if no color was chosen for it.
    ///
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    #[inline]
    pub fn defined_commander_color(&self, t: &GameTable, slot: L::Slot) -> Option<Colors> {
        if !t.can(Capability::ChoosesCommanderColor) {
            return None;
        }
        self.read_commander_color(t, slot)
    }

    #[cold]
    #[inline(never)]
    fn read_commander_color(&self, t: &GameTable, slot: L::Slot) -> Option<Colors> {
        let color = self.chosen_commander_color(slot);
        if color == Colors::NONE {
            return None;
        }
        let abilities = self.copiable(slot).face(t).abilities;
        let ability = abilities.iter().find(|a| a.chooses_commander_color())?;
        crate::coverage::hit(ability);
        Some(color)
    }
}
