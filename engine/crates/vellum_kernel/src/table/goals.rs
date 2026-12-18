//! The ways each player of a game can win, read once from the card data of the table: which
//! quantities of the game a player's win conditions read (their win goal), whether each player
//! holds any win but damage, and how many of those quantities each card can change (its
//! relevance). A search for a win tries the most relevant cards first.
//!
//! Implements: none. Indexes facts from the card vocabulary for the AI's win prover.

use vellum_card::{
    AbilityKind, Behavior, CardDef, Effect, Finish, Quantities, ShortcutOutcome, Types,
};

use super::GameTable;
use crate::ids::{CardId, Seat};

/// The table's win goals and each card's relevance to them, built with the table.
#[derive(Clone, Debug, Default)]
pub struct Goals {
    /// Per seat, whether a face of that player's cards can win the game other than by damage,
    /// or a shortcut entry of the table wins.
    has_win_goal: Vec<bool>,
    /// Per seat, the quantities that player's ways to win read.
    win_goal: Vec<Quantities>,
    /// Per game index, how many goal quantities of the players that hold the card it changes,
    /// mana among them.
    relevance: Vec<u8>,
}

impl Goals {
    /// The goals of the cards `defs`, of which each seat's lists (deck, sideboard and
    /// commander) hold the game indices in `held`, and with `shortcut_wins` true if a shortcut
    /// entry of the table ends in a win.
    pub(super) fn new(defs: &[&CardDef], held: &[Vec<usize>], shortcut_wins: bool) -> Goals {
        // Damage wins every game (see [CR 104.3b]): "If a player's life total is 0 or less,
        // that player loses the game the next time a player would receive priority."
        //
        // [CR 104.3b]: https://yawgatog.com/resources/magic-rules/#R1043b
        let mut has_win_goal = Vec::with_capacity(held.len());
        let win_goal: Vec<Quantities> = held
            .iter()
            .map(|cards| {
                let mut wins = shortcut_wins;
                let goal = cards.iter().fold(Quantities::OPPONENT_LIFE, |goal, &card| {
                    let reads = win_reads(defs[card]);
                    wins |= reads.is_some();
                    goal | reads.unwrap_or(Quantities::NONE)
                });
                has_win_goal.push(wins);
                goal
            })
            .collect();
        let anyone = win_goal.iter().fold(Quantities::NONE, |a, &b| a | b);
        let relevance = (0..defs.len())
            .map(|card| {
                let goal = (held.iter().zip(&win_goal))
                    .filter(|(cards, _)| cards.contains(&card))
                    .fold(Quantities::NONE, |a, (_, &b)| a | b);
                // A card in no seat's lists (a token, an emblem) counts against every goal.
                let goal = if goal.is_empty() { anyone } else { goal };
                // Every way to win is paid for with mana, so mana counts toward each goal.
                let goal = goal | Quantities::MANA;
                u8::try_from(changes(defs[card]).intersection(goal).len()).unwrap_or(u8::MAX)
            })
            .collect();
        Goals {
            has_win_goal,
            win_goal,
            relevance,
        }
    }
}

/// Every effect of `def`'s faces that its data says: each ability's body and each mode's.
fn effects(def: &CardDef) -> impl Iterator<Item = (AbilityKind, &'static Effect)> + '_ {
    def.faces.iter().flat_map(|f| f.abilities).flat_map(|a| {
        let body = match a.body() {
            Behavior::Data(effect) => Some(effect),
            Behavior::Custom(_) => None,
        };
        let modes = a.modes().map_or(&[][..], |modal| modal.modes);
        (body.into_iter())
            .chain(modes.iter().map(|mode| mode.effect))
            .map(move |effect| (a.kind(), effect))
    })
}

/// What the wins of `def`'s faces read, or `None` if none of them wins the game.
fn win_reads(def: &CardDef) -> Option<Quantities> {
    effects(def)
        .filter(|(_, effect)| effect.wins_game())
        .map(|(_, effect)| effect.win_reads())
        .reduce(|a, b| a | b)
}

/// The quantities `def` can change: what its faces' effects change, the mana of its mana
/// abilities and, for a permanent spell, the permanents its controller has once it resolves. A
/// land is played rather than cast and resolves as no spell (see [CR 305.1]): "A player who
/// has priority may play a land card from their hand during a main phase of their turn when
/// the stack is empty. Playing a land is a special action; it doesn't use the stack".
///
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
fn changes(def: &CardDef) -> Quantities {
    let permanent = (def.faces.iter())
        .any(|f| f.types.intersects(Types::PERMANENT) && !f.types.contains(Types::LAND));
    effects(def).fold(
        if permanent {
            Quantities::OWN_PERMANENTS
        } else {
            Quantities::NONE
        },
        |changed, (kind, effect)| {
            changed
                | effect.changes()
                | if kind == AbilityKind::Mana {
                    Quantities::MANA
                } else {
                    Quantities::NONE
                }
        },
    ) | mana_abilities(def)
}

/// [`Quantities::MANA`] if a face of `def` has a mana ability, whose body may say nothing.
fn mana_abilities(def: &CardDef) -> Quantities {
    if (def.faces.iter().flat_map(|f| f.abilities)).any(|a| a.kind() == AbilityKind::Mana) {
        Quantities::MANA
    } else {
        Quantities::NONE
    }
}

/// Whether a shortcut entry of `shortcuts` is a way to win: a loop that runs until the game
/// ends, or one whose agents' trial ends with an attack with every creature
/// ([`Finish::AttackWithAll`]), such as a loop that makes hasty tokens.
pub(super) fn shortcut_wins<'a>(
    mut shortcuts: impl Iterator<Item = &'a vellum_card::ShortcutDef>,
) -> bool {
    shortcuts.any(|shortcut| {
        matches!(
            shortcut.outcome,
            ShortcutOutcome::Win
                | ShortcutOutcome::Times {
                    finish: Finish::AttackWithAll,
                    ..
                }
        )
    })
}

impl GameTable {
    /// Whether `player` holds a way to win other than damage: a face of a card in their lists
    /// that can win the game ([`Effect::wins_game`]), even one whose win has no condition, or
    /// a shortcut entry of the table that wins, by itself or by the attack after it. A player without one runs the win prover only
    /// when an opponent's life is low, and is never checked for a proven win of theirs.
    #[inline]
    pub fn has_win_goal(&self, player: Seat) -> bool {
        (self.goals.has_win_goal.get(player.index()))
            .copied()
            .unwrap_or(false)
    }

    /// The quantities `player`'s ways to win read: what the conditions guarding the wins of
    /// their cards read ([`Effect::win_reads`]), and an opponent's life, since damage wins
    /// every game.
    pub fn win_goal(&self, player: Seat) -> Quantities {
        (self.goals.win_goal.get(player.index()))
            .copied()
            .unwrap_or(Quantities::OPPONENT_LIFE)
    }

    /// How many quantities of the win goals of the players who hold `card` its faces can
    /// change ([`Effect::changes`], with a mana ability changing [`Quantities::MANA`] and a
    /// permanent spell [`Quantities::OWN_PERMANENTS`]): a higher number matters more to a win.
    #[inline]
    pub fn relevance(&self, card: impl CardId) -> u8 {
        self.goals.relevance.get(card.index()).copied().unwrap_or(0)
    }
}
