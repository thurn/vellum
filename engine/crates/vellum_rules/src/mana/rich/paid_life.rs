//! Life that an effect lets a player pay for mana, as a source with no permanent for `mana::rich`
//! ([`super::super::paid_life`]).
//!
//! Implements: none. Collects the source and carries out its steps in a plan.

use vellum_kernel::UnsignedNumber as _;

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

use super::super::firsts::FirstUse;
use super::super::limits::ExhaustUse;
use super::super::remembered::Paying;
use super::super::toll::Toll;
use super::super::{max_extras, paid_life};
use super::{EvaluatedTerm, Extra, RichActivation, Step};

impl<L: Layout> Extra<L> {
    /// Whether it is life paid for mana, which no permanent or card makes: it has no member.
    pub(in crate::mana) fn is_paid_life(&self) -> bool {
        self.members.is_empty()
    }
}

impl<M: vellum_kernel::UnsignedNumber> RichActivation<M> {
    /// The mana that life paid for mana makes: its one term is one mana of one color.
    pub(super) fn paid_color(&self) -> ManaColor {
        ManaColor::ALL[self.terms[0].kinds.trailing_zeros() as usize]
    }
}

/// Adds to `extras` a source for each payment of life that `player` may make for mana, as often
/// as they have the life beside what `paying` still takes. Mana that no source made pays for
/// nothing that asks which source made it ([`Paying::refuses_sources`]).
#[cold]
#[inline(never)]
pub(in crate::mana) fn collect_paid_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
    extras: &mut Vec<Extra<L>>,
) -> Result<(), Full> {
    if !paid_life::possible(t) || paying.refuses_sources() {
        return Ok(());
    }
    let have = paid_life::spendable(s, t, player, paying);
    for (life, color) in paid_life::offers(s, t, player) {
        let count = u8::try_from(have / u64::from(life)).unwrap_or(u8::MAX);
        if count == 0 {
            continue;
        }
        let mut terms = [EvaluatedTerm::default(); 8];
        terms[0] = EvaluatedTerm {
            kinds: 1 << color.index(),
            amount: 1u8.into(),
            uniform: false,
        };
        let activation = RichActivation {
            ability: None,
            original_kind: 0,
            replacement: None,
            price: ManaCost::NONE,
            terms,
            own_term_count: 1,
            term_count: 1,
            type_produced: 0u8.into(),
            consumed: false,
            untaps: false,
            restricted: false,
            reserved: [0; crate::mana::KINDS],
            colored: false,
            rider: false,
            conditional: false,
            limited: false,
            exerts: false,
            exhaust: ExhaustUse::None,
            first: FirstUse::None,
            removes: None,
            puts: None,
            counted: false,
            counts_others: false,
            doubles_unspent: 0,
            doubles_multiplier: 1,
            number: 0,
            spare: 0,
            fewer: false,
            x: 0,
            toll: Toll::NONE.and_life(life.into()),
            damage: 0,
        };
        if extras.len() >= max_extras::<L>() {
            return Err(Full::here());
        }
        extras.push(Extra {
            members: Bitboard::EMPTY,
            count,
            most: 1,
            free: std::cell::OnceCell::new(),
            outcomes: std::cell::OnceCell::new(),
            // It is never merged with a permanent's ability, which this key is compared for.
            least: crate::query::DefinitionKey::default(),
            activations: vec![activation],
            repeats: true,
            unlimited: true,
            // However much life there is, a plan chooses how often to pay: paying all it might need
            // up front would leave lands untapped.
            bound: true,
            ordered: false,
        });
    }
    Ok(())
}

/// Carries out `step` of a plan if `extra`, its source, is life paid for mana. Returns whether
/// it is.
#[inline]
pub(super) fn carry_out<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    extra: &Extra<L>,
    step: &Step<L::Mana>,
) -> Result<bool, Full> {
    if !extra.is_paid_life() {
        return Ok(false);
    }
    let act = &extra.activations[step.activation];
    debug_assert_eq!(act.total_mana(), 1, "one mana for each payment");
    debug_assert!(step.made.iter().any(|n| n.to_u64() == 1));
    paid_life::pay(s, t, sink, player, act.toll.life, act.paid_color())?;
    Ok(true)
}
