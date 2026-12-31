//! Where the words of a continuous effect's duration go ([`Modification`]): before the effect,
//! after it, or between a change of power and toughness and the count that sizes it.

use super::becoming::becomes_a_subtype;
use crate::continuous::{Duration, Modification};
use crate::effect::Amount;

/// `text`, what an effect does, with its `duration` where Oracle text says it. `after` is the
/// duration as it reads after the effect.
pub(in crate::render) fn with_duration(
    text: &str,
    modifications: &[Modification],
    duration: Duration,
    after: &str,
) -> String {
    if let Some(text) = super::super::lent::spending_after_duration(text, modifications, |gains| {
        format!("{gains}{after}")
    }) {
        return text;
    }
    // "Until end of turn, target creature gains trample and gets +1/+0 for each card ...":
    // after the count the duration would read as part of it.
    let counted_after_keywords = duration == Duration::EndOfTurn
        && matches!(
            modifications,
            [
                Modification::AddKeywords(_),
                Modification::ModifyPtBy { .. }
            ]
        )
        && text.contains(" for each ");
    // "Until end of turn, target creature you control gains "{0}: ..." Only you may activate this
    // ability.": the sentence after the quotation marks is the last one.
    let sentence_after_quote = duration == Duration::EndOfTurn && text.ends_with("ability.");
    if counted_after_keywords || sentence_after_quote || duration_leads(modifications, duration) {
        let until = if duration == Duration::UntilYourNextTurn {
            "until your next turn"
        } else {
            "until end of turn"
        };
        return format!("{until}, {text}");
    }
    if let Some((change, amount)) = text.split_once(", where ") {
        return format!("{change}{after}, where {amount}");
    }
    // Oracle puts the duration before a count: "gets +1/+1 until end of turn for each creature
    // you control".
    if let [_] = modifications
        && !text.contains('"')
        && let Some((change, counted)) = text.split_once(" for each ")
    {
        return format!("{change}{after} for each {counted}");
    }
    format!("{text}{after}")
}

/// Whether an effect changes power or toughness, or sets the base ones, by an amount worked out
/// as it resolves.
pub(in crate::render) fn sizes_vary(modifications: &[Modification]) -> bool {
    modifications.iter().any(|modification| {
        let set = match modification {
            Modification::SetBasePt(power, toughness) => Some((*power, *toughness)),
            _ => None,
        };
        set.is_some_and(|(power, toughness)| {
            !matches!(power, Amount::Fixed(_)) || !matches!(toughness, Amount::Fixed(_))
        }) || (modification.pt_amounts().into_iter())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| !matches!(amount, Amount::Fixed(_)))
    })
}

fn counts_type_words(modifications: &[Modification]) -> bool {
    (modifications.iter()).any(|modification| {
        matches!(
            modification.pt_amounts(),
            Some((
                Some(Amount::TypeWordCount(_)),
                Some(Amount::TypeWordCount(_))
            ))
        )
    })
}

/// Whether the duration of an effect goes before it, because what a permanent becomes and what
/// it gains are both long: "Until end of turn, target creature you control becomes a Citizen
/// with base power and toughness 1/1 and gains hexproof."
fn duration_leads(modifications: &[Modification], duration: Duration) -> bool {
    let has = |part: fn(&Modification) -> bool| modifications.iter().any(part);
    let gains = has(|m| matches!(m, Modification::AddKeywords(_)));
    // "Until end of turn, target creature you control becomes a blue Dragon Illusion with base
    // power and toughness 4/4, loses all abilities, and gains flying."
    let becomes_another = has(|m| matches!(m, Modification::SetSubtypeWord(_)))
        && has(|m| matches!(m, Modification::SetBasePt(..)))
        && has(|m| matches!(m, Modification::LoseAllAbilities));
    match duration {
        // "Until end of turn, target creature becomes an artifact ... and gains
        // indestructible" and "Until end of turn, Angels you control gain "{T}: ...""
        Duration::EndOfTurn => {
            gains && (becomes_another || becomes_a_subtype(modifications)
                || has(|m| matches!(m, Modification::AddTypes(_))))
                // "Until end of turn, creatures you control have base power and toughness
                // X/X, where X is ...".
                || matches!(modifications, [Modification::SetBasePt(..)])
                    && sizes_vary(modifications)
                // "Until end of turn, target non-Brushwagg creature gets +1/+1 for each
                // supertype, card type, and subtype it has": after "it has" the duration would
                // read as part of it.
                || counts_type_words(modifications)
        }
        // "Until your next turn, creatures target player controls have base power and
        // toughness 1/1."
        Duration::UntilYourNextTurn => matches!(modifications, [Modification::SetBasePt(..)]),
        _ => false,
    }
}
