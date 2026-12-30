//! [`super::RuleChange::words`]'s phrases for the changes a rule makes to players themselves.

use super::spell_words::spells;
use super::{Governed, PlayerRules};
use crate::mana::ManaColor;

/// [`RuleChange::words`] of the rules that apply to the player directly.
#[allow(clippy::too_many_lines, reason = "one entry per rule")]
pub(super) fn player_words(changes: PlayerRules) -> String {
    if changes == PlayerRules::ONE_DRAW_EACH_TURN {
        return "unable to draw more than one card each turn".to_owned();
    }
    if changes == PlayerRules::CANT_DRAW_CARDS {
        return "unable to draw cards".to_owned();
    }
    let mut rules = Vec::new();
    for (rule, words) in [
        (PlayerRules::NO_MAXIMUM_HAND_SIZE, "no maximum hand size"),
        (
            PlayerRules::ONE_DRAW_EACH_TURN,
            "a limit of one draw each turn",
        ),
        (
            PlayerRules::CANT_DRAW_CARDS,
            "a prohibition on drawing cards",
        ),
        (
            PlayerRules::LIFE_CANT_CHANGE,
            "a life total that can't change",
        ),
        (PlayerRules::CANT_LOSE_LIFE, "a prohibition on losing life"),
        (
            PlayerRules::NO_LIFE_LOSS_FROM_DAMAGE,
            "no loss of life from damage",
        ),
        (
            PlayerRules::UNSPENT_MANA_LOSES_LIFE,
            "losing life for unspent mana that is lost",
        ),
        (
            PlayerRules::PROTECTION_FROM_EVERYTHING,
            "protection from everything",
        ),
        (
            PlayerRules::PROTECTION_FROM_OPPONENTS,
            "protection from each of their opponents",
        ),
        (
            PlayerRules::ACTIVATE_EXHAUST_AGAIN,
            "leave to activate exhaust abilities again",
        ),
        (
            PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN,
            "leave to look at opponents' face-down creatures",
        ),
        (
            PlayerRules::FORETELL_ANY_TURN,
            "leave to foretell on any player's turn",
        ),
        (PlayerRules::HAND_REVEALED, "a revealed hand"),
        (PlayerRules::DRAWS_REVEALED, "each card drawn revealed"),
        (PlayerRules::HEXPROOF, "hexproof"),
        (PlayerRules::SHROUD, "shroud"),
        (
            PlayerRules::CANT_LOSE_GAME,
            "a prohibition on losing the game",
        ),
        (
            PlayerRules::DONT_LOSE_AT_ZERO_LIFE,
            "no loss of the game for having 0 or less life",
        ),
        (
            PlayerRules::DAMAGE_AS_INFECT,
            "all damage dealt to them as though its source had infect",
        ),
        (
            PlayerRules::DAMAGE_AS_WITHER,
            "all damage dealt to their creatures as though its source had wither",
        ),
        (
            PlayerRules::CANT_BECOME_MONARCH,
            "a prohibition on becoming the monarch",
        ),
        (
            PlayerRules::CANT_WIN_GAME,
            "a prohibition on winning the game",
        ),
    ] {
        if changes.contains(rule) {
            rules.push(words.to_owned());
        }
    }
    let colors = changes.hexproof_colors();
    if !colors.is_empty() {
        rules.push(crate::naming::hexproof_from(colors));
    }
    for color in ManaColor::ALL {
        let kind = crate::naming::mana_color(color);
        if changes.contains(PlayerRules::keeps_unspent_mana(color)) {
            rules.push(format!("unspent {kind} mana that isn't lost"));
        }
        if changes.contains(PlayerRules::unspent_mana_becomes(color)) {
            rules.push(format!(
                "unspent mana that becomes {kind} instead of being lost"
            ));
        }
    }
    if rules.is_empty() {
        "with no change to themselves".to_owned()
    } else {
        format!("with {}", crate::naming::list(&rules, "and"))
    }
}

/// [`super::RuleChange::words`] of the rules that let a player pay life for mana.
pub(super) fn life_words(what: Governed) -> String {
    if let Governed::PayLifeForMana { life, color } = what {
        format!("paying {life} life for {color:?} mana")
    } else if let Governed::LifeForLess {
        spells: filter,
        color,
    } = what
    {
        format!(
            "paying 2 life to cast {} for less {color:?} mana",
            spells(filter)
        )
    } else if let Governed::LifeForMana(color) = what {
        format!("paying 2 life for each {color:?} mana symbol in a cost")
    } else {
        unreachable!("a rule that lets a player pay life for mana")
    }
}
