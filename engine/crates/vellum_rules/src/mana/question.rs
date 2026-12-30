//! The questions a mana ability asks as it is activated: which kind of mana it makes, what is
//! sacrificed for it, and how its own price is paid. The engine asks them of a player who activates
//! the ability with priority, and a resolving instruction that has a player activate one asks them as
//! questions of its own ([`vellum_card::PlayersEffect::ActivateManaAbilityOfEach`]).
//!
//! Implements: none. The modules of each kind of activation ask, as the rules say.

use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, Prompt, Purpose};
use crate::casting::color_for_life::special;
use crate::decision::{Choice, Decision};
use crate::fixed::Full;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{ManaType, Pending, State};
use crate::table::GameTable;

/// The question that `pending` is, if an activation of a mana ability asks it.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these pending actions are the questions of a mana ability"
)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    pending: &Pending<L>,
) -> Option<Result<Decision<L>, Full>> {
    Some(match *pending {
        // The question is about the permanent whose mana ability is being activated.
        Pending::ManaColor { slot, ability } => {
            // Only the colors the ability names: "Add {U} or {B}." asks between those two.
            // An ability whose colors depend on the game names none, and asks any color.
            let kinds = s
                .abilities(t, slot)
                .find(|&(a, _)| a == ability)
                .map_or(0, |(_, a)| a.produces().colors);
            catalog::decision_among(
                t,
                s.controller(slot),
                ChosenKind::Color,
                Prompt::new(Purpose::ManaColor),
                Bitboard::single(slot),
                |n| kinds == 0 || kinds & (1 << n) != 0,
            )
        }
        Pending::Outlet {
            slot,
            ability,
            paid,
        } => super::outlet_decision(s, t, slot, ability, paid),
        Pending::ManaType(ManaType {
            source,
            player,
            kinds,
            remaining,
            ..
        }) => {
            let most = u16::try_from(remaining.to_u64()).unwrap_or(u16::MAX);
            let prompt = Prompt::new(Purpose::ManaColor).most(most);
            super::type_question(t, player, source.slot, kinds, prompt)
        }
        Pending::ManaPrice {
            slot,
            ability,
            remaining,
            ..
        } => super::mana_price_decision(s, t, sink, slot, ability, remaining),
        Pending::ColorForLife(paying) => special::decision(s, t, paying),
        _ => return None,
    })
}

/// Goes on with the activation that asked `pending` ([`decision`]), which the choice `c` of `d`
/// answers, or returns `None` if none did.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these pending actions are the questions of a mana ability"
)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    pending: &Pending<L>,
    d: &Decision<L>,
    c: Choice,
) -> Option<Result<(), Full>> {
    let option = d.candidates.option(c);
    Some(match *pending {
        Pending::ManaColor { slot, ability } => {
            s.settle_question();
            let source = s.permanent_at(slot).expect("the mana source asked about");
            super::activate_chosen(s, t, sink, source, ability, option)
        }
        Pending::Outlet {
            slot,
            ability,
            paid,
        } => {
            s.settle_question();
            let source = s.permanent_at(slot).expect("the outlet asked about");
            let object = d.candidates.object(c);
            super::answer_outlet(s, t, sink, source, ability, paid, option, object)
        }
        Pending::ManaType(choice) => {
            s.settle_question();
            super::choose_mana_type(s, t, sink, choice, option)
        }
        Pending::ManaPrice {
            slot,
            ability,
            remaining,
            x,
        } => {
            let option = option.expect("a payment");
            super::pay_mana_price(s, t, sink, slot, ability, (remaining, x), option)
        }
        Pending::ColorForLife(paying) => {
            special::perform(s, t, sink, paying, option.expect("a number"))
        }
        _ => return None,
    })
}
