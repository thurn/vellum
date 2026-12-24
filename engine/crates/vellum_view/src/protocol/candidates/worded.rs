//! The options that are worded by what they are, whatever the card: a number that names one of
//! a prompt's fixed answers.

use vellum_engine::card::Purpose;
use vellum_engine::{Decision, Layout, Opt, UnsignedNumber as _};
use vellum_messages::Msg;

use crate::prompt::wording;

/// The message for option `o` of `d`, where the options of its purpose are always worded alike.
pub(super) fn worded_option<L: Layout>(d: &Decision<L>, o: Opt<L>) -> Option<Msg> {
    // "Discard a card", "Pay {2}" and "Decline" (see CR 118.12).
    if d.prompt.purpose == Purpose::MayPayEither {
        return match o {
            Opt::Number(way) if way.to_u8_saturating() == 0 => {
                Some(Msg::prompt_may_pay_either_discard())
            }
            Opt::Number(_) => Some(Msg::prompt_may_pay_either_pay(super::mana_text(
                d.prompt.cost,
            ))),
            Opt::Done => Some(Msg::prompt_decline()),
            _ => None,
        };
    }
    let Opt::Number(option) = o else {
        return None;
    };
    let option = option.to_u8_saturating();
    match d.prompt.purpose {
        Purpose::Learn => Some(wording::learn_option(option)),
        Purpose::SearchZone => Some(wording::search_zone_option(option)),
        Purpose::ChoosePile | Purpose::ChooseRevealedPile => Some(wording::pile_option(option)),
        _ => None,
    }
}
