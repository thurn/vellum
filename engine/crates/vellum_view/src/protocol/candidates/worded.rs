//! The options that are worded by what they are, whatever the card: a number that names one of
//! a prompt's fixed answers.

use vellum_engine::card::Purpose;
use vellum_engine::{Decision, GameTable, Layout, Observation, Opt, UnsignedNumber as _};
use vellum_messages::Msg;

use crate::prompt::wording;

/// "Discard a card", "Sacrifice a land", "Pay {2}" and "Decline": option `o` of a choice among the
/// ways to pay that the resolving ability offers (see CR 118.12).
pub(super) fn offered_way<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    o: Opt<L>,
) -> Option<Msg> {
    let Opt::Number(way) = o else {
        return (o == Opt::Done).then(Msg::prompt_decline);
    };
    let costs = vellum_engine::offered_costs(obs.resolving_ability(t)?);
    let text = vellum_card_text::render_cost(costs.get(usize::from(way.to_u8_saturating()))?);
    Some(if text.starts_with('{') {
        Msg::prompt_may_pay_either_pay(text)
    } else {
        Msg::prompt_may_pay_either_option(text)
    })
}

/// An option of a vote as its button and its announcement say it: "Past" for "past".
pub(crate) fn vote_option(option: &str) -> String {
    let mut letters = option.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// The message for option `o` of `d`, where the options of its purpose are always worded alike.
pub(super) fn worded_option<L: Layout>(d: &Decision<L>, o: Opt<L>) -> Option<Msg> {
    if o == Opt::Done
        && (d.prompt.purpose == Purpose::Choose && d.prompt.most == 1
            || matches!(
                d.prompt.purpose,
                Purpose::AdjustDie
                    | Purpose::DieModifier
                    | Purpose::RerollStoredDice
                    | Purpose::ExchangeDie
            ))
    {
        return Some(Msg::prompt_decline());
    }
    if o == Opt::Done && d.prompt.purpose == Purpose::RerollDice {
        return Some(wording::reroll_end(d.prompt));
    }
    let Opt::Number(option) = o else {
        return None;
    };
    let option = option.to_u8_saturating();
    match d.prompt.purpose {
        Purpose::Learn => Some(wording::learn_option(option)),
        Purpose::SearchZone => Some(wording::search_zone_option(option)),
        Purpose::ChooseRevealedPile if d.prompt.labels_piles() => {
            let place = d.prompt.places.get(usize::from(option))?;
            Some(wording::pile_word(d.prompt.purpose, *place))
        }
        Purpose::ChoosePile | Purpose::ChooseRevealedPile | Purpose::ExiledPiles => {
            Some(wording::pile_option(option))
        }
        Purpose::GuessManaValue => Some(wording::guess_mana_value_option(d.prompt.count, option)),
        Purpose::Sector => wording::sector_option(option),
        Purpose::IgnoreDie | Purpose::RerollDice => Some(Msg::prompt_die_result(i64::from(option))),
        Purpose::AdjustDie | Purpose::ExchangeDie => {
            let result = i64::from(option) - i64::from(d.prompt.most);
            Some(Msg::prompt_die_result(result))
        }
        Purpose::ExchangeBaseStat => {
            let [power, toughness] = d.prompt.exchanged_base_stats()?;
            Some(if option == 0 {
                Msg::prompt_exchange_die_power(power)
            } else {
                Msg::prompt_exchange_die_toughness(toughness)
            })
        }
        Purpose::DieDirection => {
            let result = i64::from(d.prompt.count) - i64::from(d.prompt.most);
            Some(if option == 0 {
                Msg::prompt_die_direction_decrease(result - 1)
            } else {
                Msg::prompt_die_direction_increase(result + 1)
            })
        }
        _ => None,
    }
}
