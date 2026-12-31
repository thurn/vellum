//! What the prompt wording's messages are filled from.

use vellum_engine::card::Purpose;
use vellum_engine::{Decision, Layout, Observation, Zone};
use vellum_messages::Msg;

use super::said::Said;

/// What fills a message's variables (the module comment of `wording.rs` lists them): the
/// record's numbers and cost, and the names and places the view gives.
#[derive(Clone, Copy, Debug, Default)]
pub struct Holes<'a> {
    pub count: u16,
    pub most: u16,
    /// The decision can end its picks without choosing an object.
    pub optional: bool,
    /// The record's mana cost, if it has one.
    pub cost: Option<&'a str>,
    pub source: Option<&'a str>,
    /// One card the filter of the asking spell or ability describes, with its article, or
    /// without it after "up to one" where an optional target pick names its target.
    pub what: Option<&'a str>,
    /// The zone the card asked about lies in.
    pub from: Option<Zone>,
    /// The card asked about belongs to a player other than the one reading the prompt, so
    /// no word of the prompt may call a place of that card's "your".
    pub others: bool,
    /// What the spell or ability that asks does, where its prompt is worded after it.
    pub does: Does,
}

/// The mana or counter cost shown by `d`'s prompt wording. For [`Purpose::Miracle`], a nonzero
/// `count` marks that the card has more than one miracle cost, so `{0}` (`ManaCost::NONE`) is
/// still displayed instead of treated as absent.
pub(in crate::prompt) fn prompt_cost<L: Layout>(
    d: &Decision<L>,
    counters: Option<(vellum_engine::state::CounterKind, u8)>,
) -> Option<String> {
    counters
        .map(|(kind, count)| super::counters_asked(kind, count))
        .or_else(|| {
            (d.prompt.cost != vellum_engine::card::ManaCost::default()
                || (d.prompt.purpose == Purpose::Miracle && d.prompt.count > 0))
                .then(|| crate::protocol::mana_text(d.prompt.cost))
        })
}

/// [`Holes::others`] for `d`, asked about the card `about`. A scry's prompt is about no one card, so
/// it reads the first card it shows, `shown`: a fateseal deals out another player's library in it. A
/// card in a shared library or graveyard has no owner, so it stays "your".
pub(in crate::prompt) fn others<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
    about: Option<L::Slot>,
    shown: Option<L::Slot>,
) -> bool {
    about
        .or(shown.filter(|_| d.prompt.purpose == Purpose::Scry))
        .and_then(|slot| obs.object(slot).owner())
        .is_some_and(|owner| owner != d.decider)
}

/// What the ability that asks does, for the prompts Arena words after it: the discard of
/// connive or recruit says what a nonland card gets, modular's question what it moves, the play of a
/// hidden card is its own offer, and a defeated Siege offers to cast its back face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    #[default]
    Nothing,
    Connive,
    Recruit,
    Modular,
    /// The optional effect puts counters on the permanent whose ability asks.
    PutCountersOnIt,
    /// The optional effect copies the spell that the ability triggered on.
    CopyThatSpell,
    /// The optional effect antes the top card of the asked player's library.
    AnteTopCard,
    /// The optional effect has the defending player play with their hand revealed.
    RevealDefendersHand,
    /// The optional effect reveals this many cards from the top of the asked player's library.
    RevealTop(u8),
    /// Return the targeted permanent to its owner's hand.
    ReturnPermanent,
    /// A permanent becomes a copy of the object that the ability has a player choose.
    CopyChosen,
    /// The spell exiles the object its caster beholds as part of the same payment.
    BeholdAndExile,
    PlayCard,
    /// The ability discovers, so the card it offers goes to the hand when it is not cast.
    Discover,
    /// A Siege's intrinsic ability, which offers to cast the card transformed.
    Siege,
    /// The choice of the permanent sacrificed for the spell's emerge cost, or of the objects its
    /// caster gives up for a lower cost.
    Emerge,
    /// The sacrifice or discard asked about discards this many cards.
    DiscardSeveral(u8),
    /// The chooser can pick only an opponent.
    ChooseOpponent,
    /// An effect changes a color or an entering permanent asks for a color.
    ChooseColor,
    /// A card of the deck may be revealed before the game to exile cards its player drafted.
    ExileDrafted,
    /// A commander asks for its color before the game begins.
    ChooseCommanderColor,
    /// A look that exiles several of the cards face down.
    ExileFaceDown,
    /// A look that puts some of the cards onto the battlefield face down.
    TurnFaceDown(vellum_engine::card::FaceDownWay),
    /// A choice of any number of objects, all of which the ability then does the same with.
    AnyNumber,
    /// Devour of a quality, such as devour Food, whose prompt names the quality.
    DevourQuality,
    /// The question offers a transform in place, for a cost or for nothing.
    Transform,
    /// The question offers to convert a permanent in place.
    Convert,
    /// Cumulative upkeep whose cost is an action, taken once for each age counter.
    UpkeepAction,
    /// A station cost that can tap a creature which stations with another number than its power.
    StationNotByPower,
    /// A spell is being cast for creatures with a total power, any of its caster's.
    CastWithPower,
}

/// The card type a sacrifice's prompt counts, as its message selects on it: 1 for creatures,
/// 2 for artifacts, 3 for nonland permanents and 0 for any other.
pub(super) fn sacrificed_kind(count: u16) -> i64 {
    use vellum_engine::card::Types;
    if count == Types::CREATURE.0 {
        1
    } else if count == Types::ARTIFACT.0 {
        2
    } else if count == u16::MAX {
        // Nonland permanents.
        3
    } else {
        0
    }
}

impl Holes<'_> {
    /// A required tap while activating differs from an offer during resolution.
    pub(super) fn tap_cost(&self) -> Said {
        match self.what {
            Some(what) if matches!(self.does, Does::Emerge | Does::AnyNumber) => {
                Said::picks(Msg::prompt_any_number_tap(what))
            }
            Some(what) if !self.optional && self.count == 0 => {
                Said::picks(Msg::prompt_tap_named_title(what))
            }
            Some(what) => Said::picks(Msg::prompt_tap_named_title(what)).declining(),
            // Harmonize can be declined to pay the full cost.
            None if self.optional => Said::picks(Msg::prompt_tap_cost_title()).declining(),
            // Conspire requires both creatures.
            None => Said::picks(Msg::prompt_tap_two_title()),
        }
    }
}
