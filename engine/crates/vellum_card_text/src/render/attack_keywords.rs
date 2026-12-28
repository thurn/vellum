//! The keywords that trigger on a declaration of attackers, exalted, battle cry and
//! myriad among them, as Oracle prints them.

use crate::ability::Ability;

/// Exalted's or battle cry's whole ability as its keyword, with Oracle's reminder text when
/// `reminder` is set: "Exalted (Whenever a creature you control attacks alone, that creature
/// gets +1/+1 until end of turn.)".
pub(super) fn attack_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    let (keyword, reminder_text) = if ability.is_exalted() {
        (
            "Exalted",
            "Whenever a creature you control attacks alone, that creature gets +1/+1 until end \
             of turn.",
        )
    } else if ability.is_battle_cry() {
        (
            "Battle cry",
            "Whenever this creature attacks, each other attacking creature gets +1/+0 until end \
             of turn.",
        )
    } else if ability.is_myriad() {
        (
            "Myriad",
            "Whenever this creature attacks, for each opponent other than defending player, you \
             may create a token that's a copy of this creature that's tapped and attacking that \
             player or a planeswalker they control. Exile the tokens at end of combat.",
        )
    } else if ability.is_decayed_trigger() {
        (
            "Decayed",
            "This creature can't block. When it attacks, sacrifice it at end of combat.",
        )
    } else if ability.is_enlist() {
        (
            "Enlist",
            "As this creature attacks, you may tap a nonattacking creature you control without \
             summoning sickness. When you do, add its power to this creature's until end of turn.",
        )
    } else {
        return None;
    };
    Some(if reminder {
        format!("{keyword} ({reminder_text})")
    } else {
        keyword.to_owned()
    })
}

/// The keyword alone of a triggered keyword ability that names it whole, for its plate on the
/// stack, including Equipment that creates its own bearer, or what champion's abilities do. None
/// for other abilities.
pub fn trigger_keyword_label(ability: &Ability, words: &crate::words::Words) -> Option<String> {
    attack_keyword(ability, false)
        .or_else(|| super::block_keywords::block_keyword(ability, false))
        .or_else(|| super::combat_triggers::combat_trigger_keyword(ability, false))
        .or_else(|| {
            super::abilities::keywords::attachment_keyword(ability, words)
                .map(|(keyword, _)| keyword.to_owned())
        })
        .or_else(|| super::abilities::firebending_label(ability, words))
        .or_else(|| super::champion::champion_label(ability, words))
}
