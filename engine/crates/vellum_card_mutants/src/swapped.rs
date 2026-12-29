//! A card's abilities with one token or card they create swapped for another.

use vellum_card::{
    Ability, Army, Behavior, CardDef, Effect, KeywordEffect, Modal, Mode, SizedTokens,
};

use super::{leak, leak_slice, rewrite};

/// `list` with each ability that creates `old` creating `made` instead, in its effect or in
/// one of its modes.
pub(super) fn swapped(
    list: &'static [Ability],
    old: &'static CardDef,
    made: &'static CardDef,
) -> &'static [Ability] {
    let mut changed = false;
    let abilities: Vec<Ability> = list
        .iter()
        .map(|&ability| {
            if let Some(modal) = ability.modes() {
                let modes: Vec<Option<Effect>> = modal
                    .modes
                    .iter()
                    .map(|mode| replaced(mode.effect, old, made))
                    .collect();
                let shared = modal.shared.and_then(|shared| replaced(shared, old, made));
                if shared.is_none() && modes.iter().all(Option::is_none) {
                    return ability;
                }
                changed = true;
                let modes = modes
                    .into_iter()
                    .zip(modal.modes)
                    .map(|(effect, &mode)| match effect {
                        Some(effect) => Mode {
                            effect: leak(effect),
                            ..mode
                        },
                        None => mode,
                    })
                    .collect();
                return ability.with_modes(leak(Modal {
                    modes: leak_slice(modes),
                    shared: shared.map(leak).or(modal.shared),
                    ..*modal
                }));
            }
            match ability.body() {
                Behavior::Data(effect) => match replaced(effect, old, made) {
                    Some(effect) => {
                        changed = true;
                        super::abilities::with_effect(&ability, effect)
                    }
                    None => ability,
                },
                Behavior::Custom(_) => ability,
            }
        })
        .collect();
    if changed { leak_slice(abilities) } else { list }
}

/// `effect` with each instruction that creates `old` creating `made` instead, or `None` if
/// none does. It walks the same children as [`Effect::any`].
pub(super) fn replaced(
    effect: &'static Effect,
    old: &'static CardDef,
    made: &'static CardDef,
) -> Option<Effect> {
    rewrite(effect, &|effect| match *effect {
        Effect::CreateTokens {
            player,
            token,
            count,
            arrival,
        } if std::ptr::eq(token, old) => Some(Effect::CreateTokens {
            player,
            token: made,
            count,
            arrival,
        }),
        Effect::CreateSizedTokens(sized) if std::ptr::eq(sized.token, old) => {
            Some(Effect::CreateSizedTokens(leak(SizedTokens {
                token: made,
                ..*sized
            })))
        }
        Effect::CreateTokensWithCounters(created) if std::ptr::eq(created.token, old) => Some(
            Effect::CreateTokensWithCounters(leak(vellum_card::CounteredTokens {
                token: made,
                ..*created
            })),
        ),
        Effect::CreateTokensBlocking(created) if std::ptr::eq(created.token, old) => {
            Some(Effect::CreateTokensBlocking(vellum_card::BlockingTokens {
                token: made,
                ..created
            }))
        }
        Effect::CreateTokensAttachedToPlayer {
            controller,
            token,
            amount,
            attached_to,
        } if std::ptr::eq(token, old) => Some(Effect::CreateTokensAttachedToPlayer {
            controller,
            token: made,
            amount,
            attached_to,
        }),
        Effect::Amass {
            player,
            army,
            count,
        } if std::ptr::eq(army.token, old) => Some(Effect::Amass {
            player,
            army: Army {
                token: made,
                ..army
            },
            count,
        }),
        Effect::GetEmblem { player, emblem } if std::ptr::eq(emblem, old) => {
            Some(Effect::GetEmblem {
                player,
                emblem: made,
            })
        }
        Effect::Keyword(keyword) => replaced_in_keyword(keyword, old, made),
        _ => None,
    })
}

/// [`replaced`] for the instruction of one keyword.
fn replaced_in_keyword(
    keyword: &'static KeywordEffect,
    old: &'static CardDef,
    made: &'static CardDef,
) -> Option<Effect> {
    match *keyword {
        KeywordEffect::Incubate {
            player,
            count,
            token,
        } if std::ptr::eq(token, old) => Some(Effect::Keyword(leak(KeywordEffect::Incubate {
            player,
            count,
            token: made,
        }))),
        KeywordEffect::Recruit { player, token } if std::ptr::eq(token, old) => {
            Some(Effect::Keyword(leak(KeywordEffect::Recruit {
                player,
                token: made,
            })))
        }
        KeywordEffect::Investigate {
            player,
            count,
            token,
        } if std::ptr::eq(token, old) => Some(Effect::Keyword(leak(KeywordEffect::Investigate {
            player,
            count,
            token: made,
        }))),
        KeywordEffect::InvestigateTimes {
            player,
            times,
            token,
        } if std::ptr::eq(token, old) => {
            Some(Effect::Keyword(leak(KeywordEffect::InvestigateTimes {
                player,
                times,
                token: made,
            })))
        }
        KeywordEffect::Endure {
            objects,
            count,
            token,
        } if std::ptr::eq(token, old) => Some(Effect::Keyword(leak(KeywordEffect::Endure {
            objects,
            count,
            token: made,
        }))),
        KeywordEffect::CreateAttached { player, token, to } if std::ptr::eq(token, old) => {
            Some(Effect::Keyword(leak(KeywordEffect::CreateAttached {
                player,
                token: made,
                to,
            })))
        }
        _ => None,
    }
}
