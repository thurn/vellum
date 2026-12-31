//! Which instructions Oracle text joins into one sentence: with ", then" or with "and".

use crate::effect::{
    Amount, Arrival, Effect, KeywordEffect, Objects, Players, PlayersEffect, Tally,
};
use crate::{CounterKind, Modification};

mod chosen_target;
mod together;

/// [`joined_by_then`], or "Create a 2/1 green Spider creature token with reach, then you gain 1
/// life for each Spider you control", or "Investigate, then target creature gets +1/+1 until end
/// of turn for each Clue you control", whose count includes the token just created.
pub(super) fn continues_with_then(before: &Effect, after: &Effect) -> bool {
    let counts_the_token = matches!(
        (before, after),
        (
            Effect::CreateTokens {
                player: Players::You,
                count: Amount::Fixed(1),
                ..
            },
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Count(_),
            }
        ) | (
            Effect::Keyword(KeywordEffect::Investigate {
                player: Players::You,
                ..
            }),
            Effect::Modify {
                modifications: [Modification::ModifyPtBy {
                    power: Amount::Count(_),
                    ..
                }],
                ..
            }
        ) | (
            // "You get {E}, then it gets +X/+X ..., where X is the amount of {E} you have."
            Effect::AddPlayerCounters {
                kind: CounterKind::Energy,
                ..
            },
            Effect::Modify {
                modifications: [Modification::ModifyPtBy {
                    power: Amount::PlayerCounters(_, CounterKind::Energy),
                    ..
                }],
                ..
            }
        ) | (
            // "You get {TK}, then you may put a sticker on a nonland permanent you own."
            Effect::AddPlayerCounters {
                kind: CounterKind::Ticket,
                ..
            },
            Effect::Choice(vellum_card::ChoiceEffect::PlaceSticker { .. })
        )
    );
    counts_the_token || joined_by_then(before, after)
}

/// Whether `walk` visits a read of what an instruction sacrificed ([`Objects::Sacrificed`]).
fn reads_sacrificed(walk: impl FnOnce(&mut dyn FnMut(crate::Node<'_>))) -> bool {
    let mut found = false;
    walk(&mut |node| {
        found |= matches!(node, crate::Node::Objects(Objects::Sacrificed));
    });
    found
}

/// "Draw X cards, then you may put a permanent card with mana value X or less from your hand
/// onto the battlefield, where X is ...", or "draw X cards, then mill X cards, where X is that
/// creature's power": one sentence, so that its end explains both.
fn draws_and_puts_x(before: &Effect, after: &Effect) -> bool {
    if let (Effect::Draw { count, .. }, Effect::Mill { count: milled, .. }) = (before, after) {
        return count == milled && reads_sacrificed(|visit| count.walk(visit));
    }
    let (Effect::Draw { count, .. }, Effect::Choose { hidden: true, .. }) = (before, after) else {
        return false;
    };
    reads_sacrificed(|visit| count.walk(visit)) && reads_sacrificed(|visit| after.walk(visit))
}

/// Whether `effect` has a player reorder their graveyard.
pub(super) const fn reorders(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Keyword(KeywordEffect::Players(PlayersEffect::ReorderGraveyard(_)))
    )
}

/// Whether Oracle text joins two instructions with ", then": "draw a card, then discard a
/// card", "shuffles ... into their library, then draws seven cards".
#[allow(clippy::too_many_lines, reason = "one arm per pair of instructions")]
pub(super) fn joined_by_then(before: &Effect, after: &Effect) -> bool {
    if let (Effect::Exile(_), Effect::PutOntoBattlefield(onto)) = (before, after) {
        return onto.objects == Objects::Those;
    }
    if super::Ctx::draws_for_each_other_spell_cast(before, after) {
        return true;
    }
    if draws_for_each_discard(before, after) {
        return false;
    }
    if draws_and_puts_x(before, after) {
        return true;
    }
    matches!(
        (before, after),
        (
            // "Draw four cards, then discard three cards at random."
            Effect::Draw { .. },
            Effect::Discard { .. }
                | Effect::PutBack { .. }
                | Effect::DiscardAtRandom { .. }
                | Effect::DiscardAnyNumberAtRandom { .. }
        ) | (
            // "Return up to one target instant card and up to one target sorcery card from your
            // graveyard to your hand, then discard a card."
            Effect::ReturnToHand(Objects::And(..)),
            Effect::Discard { .. }
        ) | (
            // "Draw a card for each artifact you control, then put this artifact into its owner's
            // library third from the top."
            Effect::Draw { .. },
            Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
        ) | (
            // "Return this card to its owner's hand, then discard a card at random." "Return a card
            // at random from your graveyard to your hand, then reorder your graveyard as you
            // choose."
            Effect::ReturnToHand(_),
            Effect::DiscardAtRandom { .. }
                | Effect::Keyword(KeywordEffect::Players(PlayersEffect::ReorderGraveyard(_)))
        ) | (
            // "Put target creature on top of its owner's library, then fateseal 2."
            Effect::PutIntoLibrary { .. },
            Effect::Fateseal {
                library: Players::EachOpponent,
                ..
            }
        ) | (
            // "Exile target creature, then proliferate", "counter target spell, then proliferate".
            Effect::Exile(_) | Effect::AddCounters { .. } | Effect::Counter(_),
            Effect::Proliferate
        ) | (
            // "Target player scries X, then draws a card".
            Effect::Discard { .. }
                | Effect::DiscardAtRandom { .. }
                | Effect::DiscardAnyNumberAtRandom { .. }
                | Effect::ShuffleInto { .. }
                | Effect::ShuffleTogether { .. }
                | Effect::PutAnyOnBottom { .. }
                | Effect::ExchangeZones(_)
                | Effect::Scry { .. },
            Effect::Draw { .. }
        ) | (
            Effect::ShuffleTogether { .. },
            Effect::ForEachPlayer {
                starting_with_you: false,
                effect: Effect::Draw {
                    player: Players::ThatPlayer,
                    count: crate::Amount::ShuffledFor(Players::ThatPlayer),
                },
                ..
            }
        ) | (
            // "You get X {E}, then you may pay any amount of {E}".
            Effect::AddPlayerCounters { .. },
            Effect::MayPayAnyCounters { .. }
        ) | (
            Effect::Exile(Objects::InZoneOf { .. }),
            Effect::ShuffleInto { .. }
        ) | (
            // "Choose a card name, then target player mills a card". "Target opponent reveals their
            // hand" is a sentence of its own (Fertile Imagination).
            Effect::ChooseValue { .. },
            Effect::Mill { .. }
        ) | (
            // "Create a creature token, then mill a card."
            Effect::CreateTokens {
                player: Players::You,
                ..
            },
            Effect::Mill {
                player: Players::You,
                ..
            }
        ) | (
            // "Mill a card, then draw a card."
            Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            }
        ) | (
            // "This creature gets +X/+0 until end of turn, then you may have it fight that
            // creature."
            Effect::Modify { .. },
            Effect::May {
                effect: Effect::Fight(..),
                ..
            }
        ) | (
            // "Target player draws a card, then up to one target creature you control connives."
            Effect::Draw { .. },
            Effect::Keyword(KeywordEffect::Connive {
                objects: Objects::Target(_),
                ..
            })
        ) | (
            // "Mill two cards, then you may return a permanent card from your graveyard to your
            // hand." The optional step must be the milling player's own and must not name a
            // target, since Oracle's choice happens on resolution.
            Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::May {
                player: Players::You,
                effect: Effect::ReturnToHand(
                    Objects::Matching(..) | Objects::CardsIn { .. } | Objects::Those
                ),
            }
        ) | (
            // "Exile Jace, then return him to the battlefield transformed".
            Effect::Exile(Objects::This),
            Effect::ReturnTransformed {
                cards: Objects::This | Objects::Those,
                ..
            } | Effect::ReturnToBattlefield(Objects::Those)
                // "Exile ~, then return target card to your hand."
                | Effect::ReturnToHand(_)
                | Effect::ShuffleInto { .. }
                | Effect::ShuffleTogether { .. }
        )
    ) || matches!(
        (before, after),
        (Effect::ChooseValue { .. }, Effect::Reveal(objects))
            if !matches!(
                objects,
                Objects::InZoneOf { .. }
                    | Objects::LookedAt
                    | Objects::TriggeringSpellTarget
                    | Objects::TriggeredDealer
                    | Objects::WasAttachedToThis(_)
                    | Objects::WasAttachedToTarget(..)
                    | Objects::HostOfTarget(_)
                    | Objects::OtherExiledWithThis
            )
    )
}

/// "Discard a card. Then draw a card for each card you've discarded this turn."
fn draws_for_each_discard(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::Discard { .. },
            Effect::Draw {
                count: Amount::Tally(_, Tally::CardsDiscarded, _),
                ..
            }
        )
    )
}

/// Whether Oracle starts a new sentence with "Then", as with a draw for half the X counters
/// the preceding instruction put on a permanent, or for each card discarded this turn.
pub(super) fn starts_sentence_with_then(before: &Effect, after: &Effect) -> bool {
    draws_for_each_discard(before, after)
        || matches!((before, after), (Effect::Throw(_), Effect::Destroy { objects: Objects::This, .. }))
        // "Draw a card. Then you may exile an artifact or creature card from your hand."
        || matches!(
            (before, after),
            (Effect::Draw { .. }, Effect::Choose { optional: true, prompt, .. })
                if prompt.places[0] == crate::Place::Exile
        )
        || super::shared_subject::counts_the_counter_just_put(before, after)
        || matches!(
            (before, after),
            (_, Effect::Amass { .. } | Effect::Shuffle { .. })
                // "Target player activates a mana ability of each land they control. Then that player
                // loses all unspent mana and you add the mana lost this way."
                | (
                    Effect::Keyword(KeywordEffect::Players(
                        PlayersEffect::ActivateManaAbilityOfEach { .. },
                    )),
                    Effect::Keyword(KeywordEffect::Players(PlayersEffect::TakeUnspentMana(_))),
                )
                // "Put a blight counter on it. Then for each blight counter on it, ..."
                | (Effect::AddCounters { .. }, Effect::LoseLifeUnlessEach { .. })
                // "Double the number of each kind of counter on it. Then for each nontoken permanent
                // attached to it, create a token that's a copy of that permanent ..."
                | (
                    Effect::DoubleCounters { .. },
                    Effect::CreateCopies {
                        arrival: crate::Arrival {
                            attached_to: Some(_),
                            ..
                        },
                        ..
                    }
                )
                // "Exile up to one target ... card ... with a memory counter on it. Then for each
                // creature card you own in exile with a memory counter on it, create ..."
                | (
                    Effect::AddCounters { .. },
                    Effect::CreateCopies {
                        of: Objects::All {
                            zone: crate::Zone::Exile,
                            ..
                        },
                        ..
                    }
                )
                // "Copy that spell, except the copy isn't legendary. Then put a +1/+1 counter on
                // this creature."
                | (Effect::CopySpell { .. }, Effect::AddCounters { .. })
                // "Double the power and toughness of target creature you control until end of
                // turn. Then it fights ..."
                | (
                    Effect::Modify {
                        modifications: [Modification::MultiplyPt { .. }],
                        ..
                    },
                    Effect::Fight(..)
                )
                // "Create a token that's a copy of it. Then exile all other Nightmare tokens
                // you control."
                | (Effect::CreateCopies { .. }, Effect::Exile(Objects::ExceptThose(_)))
                // "Create a token that's a copy ... Then if ..., you win the game."
                | (Effect::CreateCopies { .. }, Effect::If { then: Effect::WinGame(_), .. })
                // "Put X +1/+1 counters on Sita Varma. Then you may have the base power and
                // toughness of each other creature you control become ..."
                | (
                    Effect::AddCounters { .. },
                    Effect::May {
                        effect: Effect::Modify {
                            modifications: [Modification::SetBasePt(..)],
                            ..
                        },
                        ..
                    }
                )
                | (
                    Effect::AddCounters {
                        count: Amount::X,
                        ..
                    },
                    Effect::Draw {
                        count: Amount::Half { of: Amount::X, .. },
                        ..
                    }
                )
        )
}

/// Whether `effect` is a sentence of its own after the damage it reads: "Razor Rings deals 4 damage
/// to target creature. You gain life equal to the excess damage dealt this way."
const fn gains_excess_damage(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::GainLife {
            amount: Amount::ExcessDamage(_),
            ..
        }
    )
}

/// Whether Oracle text joins two instructions with "and": a player losing life and you
/// gaining it, one player gaining life and getting counters, creating tokens and exiling cards,
/// or putting counters on something and drawing a card (Yawgmoth, Thran Physician).
#[allow(clippy::too_many_lines)] // One match, a pattern per pair of instructions.
pub(super) fn joined_by_and(before: &Effect, after: &Effect, following: Option<&Effect>) -> bool {
    if let (
        Effect::GainLife { player: first, .. },
        Effect::AddPlayerCounters { player: second, .. },
    ) = (before, after)
    {
        return first == second;
    }
    if gains_excess_damage(after) {
        return false;
    }
    // "Put a charge counter on this artifact and note the type and amount of mana spent".
    if let Effect::Keyword(crate::KeywordEffect::NoteManaAmountSpent) = after {
        return matches!(before, Effect::AddCounters { .. });
    }
    // "Put a +1/+1 counter on target attacking creature and untap it."
    if let (
        Effect::AddCounters {
            objects: Objects::Target(counted),
            ..
        },
        Effect::Untap(Objects::Target(untapped)),
    ) = (before, after)
    {
        return counted == untapped;
    }
    // A single counter on the source and a single draw share a sentence, unless the draw
    // already forms a sentence with the discard that follows it.
    if let (
        Effect::AddCounters {
            objects: Objects::This,
            count: Amount::Fixed(1),
            ..
        },
        Effect::Draw {
            player: Players::You,
            count: Amount::Fixed(1),
        },
    ) = (before, after)
    {
        return !matches!(
            following,
            Some(Effect::Discard {
                player: Players::You,
                ..
            })
        );
    }
    if loses_life_and(before, after) {
        return true;
    }
    matches!(
        (before, after),
        (
            // "Sacrifice it and each opponent loses 1,000 life."
            Effect::Sacrifice(Objects::This),
            // "Sacrifice it and create a Treasure token."
            Effect::LoseLife {
                player: Players::EachOpponent,
                ..
            } | Effect::CreateTokens {
                player: Players::You,
                ..
            }
        ) | (
            // "Draw a card and put a +1/+1 counter on this creature."
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            Effect::AddCounters {
                objects: Objects::This,
                kind: crate::CounterKind::PlusOne,
                count: Amount::Fixed(1),
            }
        ) | (
            // "Put a +1/+1 counter on Syr Vondam and you gain 1 life."
            Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(1),
                ..
            },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            Effect::CreateTokens {
                player: Players::You,
                ..
            },
            Effect::Exile(_)
        ) | (
            // "It deals 1 damage to target opponent and you gain 1 life."
            Effect::DealDamage { .. },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            // "Create a tapped 4/4 Beast creature token and untap this creature."
            Effect::CreateTokens {
                player: Players::You,
                arrival: Arrival::TAPPED,
                ..
            },
            Effect::Untap(Objects::This)
        ) | (
            Effect::ReturnToHand(Objects::This),
            Effect::Venture {
                player: Players::You
            }
        ) | (
            // "Put a -1/-1 counter on up to one target creature and draw a card".
            Effect::AddCounters {
                objects: Objects::Target(_),
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            }
        ) | (
            // "You gain 3 life and draw a card", "you gain 1 life and scry 1", "you gain 3
            // life and create two 2/1 green Spider creature tokens with reach".
            Effect::GainLife {
                player: Players::You,
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            } | Effect::Scry {
                player: Players::You,
                ..
            } | Effect::CreateTokens {
                player: Players::You,
                ..
            }
        )
    )
}

/// "Target player loses 1 life and you gain 1 life", "you lose 1 life and create a Clue token".
const fn loses_life_and(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::LoseLife { .. },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            Effect::LoseLife {
                player: Players::You,
                ..
            },
            Effect::CreateTokens {
                player: Players::You,
                ..
            }
        )
    )
}

/// Adds `clause` to `clauses`, joined to the last with ", then" where `then` says so:
/// "Choose a card name, then target player mills a card".
pub(super) fn push_joined(clauses: &mut Vec<String>, clause: String, then: bool) {
    match clauses.last_mut() {
        Some(last) if then => {
            last.push_str(", then ");
            last.push_str(&clause);
        }
        _ => clauses.push(clause),
    }
}
