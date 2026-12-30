//! The cards a prompt holds up off the table in its tray, as the web interface's `trayOf`
//! (`ui/src/stage/prompt.ts`) lists them: a pick's tray as one pile, such as the top of a
//! library searched, a split's two piles, each laid out for as many cards as it must come to
//! hold, marked as a put-back where the cards go from the hand onto the library, or as a pick
//! where some are taken out of the library, and the cards a yes or no or a choice among answers
//! is about, as one pile, the two piles a player chooses between, and the hand looked at before a choice from a list or the land that asks for its type. And the one beat in which a prompt that holds cards up changes what
//! the table shows,
//! as the web's `Prompts.#mark` plays it.

use game_table::words::Words;
use vellum_messages::Msg;
use vellum_protocol::prompt::{
    ButtonId, PartName, Pile, PlaceName, PromptView, Purpose, ShapeBody, TrayGroup,
};
use vellum_protocol::protocol::{ObjectId, Side, ZoneName};
use vellum_protocol::script::OwnStep;

use super::{
    Shown, Steps, begin_spans, end_spans, mark_spans, modal_selection, on_table, unlocks_beside,
    ways,
};
use game_play::light::Span;
use game_table::table::{Held, PileSymbol, TrayKind, Turned};
use glam::Vec2;
use kit_base::tokens::{color, space};
use kit_text::text::TypeStyle;
use kit_ui::element::{Anchor, Element, Justify, row, text};

/// The most piles a tray holds: one for each player of a game.
const MOST_PILES: usize = 6;
const IN_ORDER: [usize; MOST_PILES] = [0, 1, 2, 3, 4, 5];

/// `first` and then `empty` for the rest of the piles.
fn filled<T: Copy, const N: usize>(first: [T; N], empty: T) -> [T; MOST_PILES] {
    let mut all = [empty; MOST_PILES];
    all[..N].copy_from_slice(&first);
    all
}

/// The cards a prompt holds up, pile by pile, borrowed from its state, so that comparing two
/// states allocates nothing: one pile or two, how many cards each of two must come to hold,
/// where the prompt says, and how two are laid out. A pick's tray grouped by owner holds a
/// pile for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piles<'a> {
    cards: [&'a [ObjectId]; MOST_PILES],
    rooms: [Option<u16>; MOST_PILES],
    /// The index of each held pile in `ShapeBody::Split::piles` (in order when every pile is
    /// shown, or starting at 1 with `count == 1` when the first pile is closed and empty).
    indices: [usize; MOST_PILES],
    count: usize,
    kind: Kind,
    /// Which side of each pile's cards shows.
    turned: [Turned; MOST_PILES],
    /// What the library the cards come from shows over it.
    symbol: PileSymbol,
}

/// The library row of an Order Cards prompt, in screen order from left to right.
#[must_use]
pub fn ordered_cards(prompt: &PromptView) -> Option<&[ObjectId]> {
    let ShapeBody::Split { piles } = &prompt.body else {
        return None;
    };
    match &piles[..] {
        [first, second]
            if first.closed
                && first.cards.is_empty()
                && !second.closed
                && matches!(
                    second.place,
                    Some(PlaceName::Top | PlaceName::OnTop | PlaceName::Bottom)
                ) =>
        {
            Some(&second.cards)
        }
        _ => None,
    }
}

/// How a tray of piles is laid out (`TrayKind`), without a fan's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Boxes,
    Pick,
    RevealPick,
    Look,
    LookOverList,
    SingleBox,
    Surveil,
    Scry,
    Fan,
    PutBack,
    Stacked,
    Choice,
    Owned,
}

/// Which side of the cards of `pile` shows.
fn turned(pile: &Pile) -> Turned {
    match (pile.face_down, pile.closed) {
        (false, _) => Turned::Up,
        (true, false) => Turned::Down,
        (true, true) => Turned::DownClosed,
    }
}

/// What a library shows over it while a split for `purpose` holds its cards up.
fn symbol(purpose: Purpose) -> PileSymbol {
    if purpose == Purpose::Explore {
        PileSymbol::Compass
    } else {
        PileSymbol::Eye
    }
}

impl Kind {
    /// How a split into `onto` and `from` is laid out, as the web's `trayOf` decides: a fan
    /// while the first pile takes cards out of the library to somewhere else and the second
    /// leaves them on the library (a look that puts two of them into the hand: Arena shows one
    /// fan). Surveil and explore sort both destinations in boxes, and a scry lays both in one row with the
    /// library between them (`TrayKind::Scry`). A put-back shows the pile
    /// that goes on top of the library beside the rest of the hand. Cards separated into two
    /// piles lie with the first pile, the face-down one, over the second.
    fn of(purpose: Purpose, onto: &Pile, from: &Pile) -> Self {
        let taken = matches!(
            onto.place,
            Some(
                PlaceName::Hand | PlaceName::Graveyard | PlaceName::Exile | PlaceName::Battlefield
            )
        );
        let left = matches!(from.place, Some(PlaceName::Top | PlaceName::Bottom));
        if matches!(purpose, Purpose::Surveil | Purpose::Explore) {
            Self::Surveil
        } else if purpose.separates() {
            Self::Stacked
        } else if purpose == Purpose::Scry
            && onto.place == Some(PlaceName::Bottom)
            && from.place == Some(PlaceName::Top)
        {
            Self::Scry
        } else if !onto.closed && taken && left {
            Self::Fan
        } else if onto.place == Some(PlaceName::OnTop) && from.place.is_none() {
            Self::PutBack
        } else {
            Self::Boxes
        }
    }
}

impl Kind {
    /// How the cards a choice from a list is about lie. The land that asks for its type lies
    /// where the question of its life that may follow holds it, so it stays put from one to the
    /// other. A hand looked at before the choice lies in one row over the list, a shorter one
    /// over a searchable list.
    fn under_list(prompt: &PromptView) -> Self {
        if prompt.is(Purpose::BasicLandType) {
            Kind::Boxes
        } else if crate::prompts::catalog::is_searchable(prompt) {
            Kind::LookOverList
        } else {
            Kind::Look
        }
    }
}

impl<'a> Piles<'a> {
    #[must_use]
    pub fn is_reveal_pick(self) -> bool {
        matches!(
            self.kind,
            Kind::RevealPick | Kind::Look | Kind::LookOverList
        )
    }

    /// One pile of `cards`, face up.
    fn one(cards: &'a [ObjectId], kind: Kind) -> Self {
        Self {
            cards: filled([cards], &[]),
            rooms: [None; MOST_PILES],
            indices: IN_ORDER,
            count: 1,
            kind,
            turned: [Turned::Up; MOST_PILES],
            symbol: PileSymbol::Eye,
        }
    }

    /// A pile for each of a pick's groups, its box as wide as its own cards rather than the
    /// whole tray's.
    fn owned(groups: &'a [TrayGroup]) -> Self {
        let mut piles = Self::one(&[], Kind::Owned);
        piles.count = groups.len().min(MOST_PILES);
        for (index, group) in groups.iter().take(MOST_PILES).enumerate() {
            piles.cards[index] = &group.cards;
            piles.rooms[index] = u16::try_from(group.cards.len()).ok();
        }
        piles
    }

    /// The cards `prompt` holds up: a pick's non-empty tray, a split's two piles, or the cards
    /// a yes or no or a choice among answers is about, unless the choice is among the ways to
    /// use a card, which shows the card once a way instead (`super::mode`), or the doors of a Room,
    /// which stays where it lies. None for any other
    /// prompt, which picks what it asks about where it lies, for one the table does not show
    /// (`super::on_table`), or for a split whose piles hold no card.
    #[must_use]
    pub fn of(prompt: &'a PromptView) -> Option<Self> {
        if !on_table(prompt) || super::separates_permanents(prompt) {
            return None;
        }
        // A split whose piles hold no card holds nothing up. A session that could not find the
        // cards it asked about has sent one: an "Order Cards" prompt with its one pile empty,
        // whose box was laid out for one card and drew nothing in it, with "Bottom" and "Top"
        // crammed together under it. Such a prompt shows its words and button alone.
        if let ShapeBody::Split { piles } = &prompt.body
            && piles.iter().all(|pile| pile.cards.is_empty())
        {
            return None;
        }
        let closed_empty = |pile: &Pile| pile.closed && pile.cards.is_empty();
        match &prompt.body {
            ShapeBody::Pick { tray, .. } if !tray.is_empty() && !prompt.tray_groups.is_empty() => {
                Some(Self::owned(&prompt.tray_groups))
            }
            ShapeBody::Pick { tray, .. } if !tray.is_empty() => {
                let tabs = (prompt.buttons.iter())
                    .any(|button| matches!(button.id, ButtonId::ShowZone { .. }));
                let kind = if prompt.purpose.takes_by_type()
                    || (prompt.is(Purpose::Look)
                        && prompt.part == PartName::Whether
                        && prompt
                            .from
                            .is_some_and(|from| from.zone == ZoneName::Library))
                {
                    Kind::RevealPick
                } else if prompt
                    .from
                    .is_some_and(|from| from.zone == ZoneName::Library)
                {
                    // Arena's search browser holds a library's cards up in one fan of full-size
                    // cards, which scrolls with the cards past its ends stacked there
                    // (`0VsYGs88NXA 26:50`), never in rows.
                    Kind::RevealPick
                } else if tabs
                    // Cards of exile whatever asks for them, though a permanent that asks as it
                    // enters has no `from`.
                    || prompt.is(Purpose::Process)
                    || prompt.from.is_some_and(|lies| {
                        (lies.zone == ZoneName::Hand && lies.player != Side::YOU)
                            || (matches!(lies.zone, ZoneName::Exile | ZoneName::Ante)
                                && prompt.is(Purpose::Choose))
                    })
                {
                    Kind::Fan
                } else {
                    Kind::Pick
                };
                Some(Self::one(tray, kind))
            }
            ShapeBody::YesNo { about, .. } if !about.is_empty() => {
                Some(Self::one(about, Kind::Boxes))
            }
            // Both piles are shown, also when one is empty.
            ShapeBody::Mode { piles, .. } if !piles.is_empty() => match &piles[..] {
                [first, second] => Some(Self {
                    cards: filled([&first.cards, &second.cards], &[]),
                    count: 2,
                    turned: filled([turned(first), turned(second)], Turned::Up),
                    ..Self::one(&[], Kind::Choice)
                }),
                _ => None,
            },
            ShapeBody::Mode { about, .. }
                if !about.is_empty()
                    && ways(prompt).next().is_none()
                    && !unlocks_beside(prompt)
                    && modal_selection(prompt).is_none() =>
            {
                Some(Self::one(about, Kind::Boxes))
            }
            ShapeBody::Catalog { about, .. } if !about.is_empty() => {
                Some(Self::one(about, Kind::under_list(prompt)))
            }
            ShapeBody::Split { piles } => match &piles[..] {
                [first, second] if closed_empty(first) || closed_empty(second) => {
                    let (shown, index) = if closed_empty(first) {
                        (second, 1)
                    } else {
                        (first, 0)
                    };
                    Some(Self {
                        cards: filled([&shown.cards], &[]),
                        rooms: filled([shown.exactly], None),
                        indices: filled([index, 1 - index], 0),
                        count: 1,
                        kind: Kind::SingleBox,
                        turned: filled([turned(shown)], Turned::Up),
                        symbol: PileSymbol::Eye,
                    })
                }
                [first, second] => Some(Self {
                    cards: filled([&first.cards, &second.cards], &[]),
                    rooms: filled([first.exactly, second.exactly], None),
                    indices: IN_ORDER,
                    count: 2,
                    kind: Kind::of(prompt.purpose, first, second),
                    turned: filled([turned(first), turned(second)], Turned::Up),
                    symbol: symbol(prompt.purpose),
                }),
                _ => None,
            },
            _ => None,
        }
    }

    /// The index in `ShapeBody::Split::piles` for each pile held in the tray.
    #[must_use]
    pub fn pile_indices(&self) -> &[usize] {
        &self.indices[..self.count]
    }

    /// Whether the prompt lifts this card into the tray.
    #[must_use]
    pub fn contains(&self, card: ObjectId) -> bool {
        self.cards[..self.count]
            .iter()
            .any(|pile| pile.contains(&card))
    }

    /// The piles as the table holds them up. A fan keeps the order of `up`, the tray held up
    /// until now, for the cards still in it, so that a card clicked stays where it lies; the
    /// cards new to it follow, those left in the library first, as they were dealt.
    #[must_use]
    pub fn held(&self, up: Option<&Held>) -> Held {
        let piles = &self.cards[..self.count];
        let kind = match self.kind {
            Kind::Boxes => TrayKind::Boxes,
            Kind::Pick => TrayKind::Pick,
            Kind::RevealPick => TrayKind::RevealPick,
            Kind::Look => TrayKind::Look,
            Kind::LookOverList => TrayKind::LookOverList,
            Kind::SingleBox => TrayKind::SingleBox,
            Kind::Surveil => TrayKind::Surveil,
            Kind::Scry => TrayKind::Scry,
            Kind::PutBack => TrayKind::PutBack,
            Kind::Stacked => TrayKind::Stacked,
            Kind::Choice => TrayKind::Choice,
            Kind::Owned => TrayKind::Owned,
            Kind::Fan => {
                let all = || piles.iter().rev().flat_map(|pile| pile.iter().copied());
                let kept: &[ObjectId] = match up.map(|up| &up.kind) {
                    Some(TrayKind::Fan { order }) => order,
                    _ => &[],
                };
                let mut order: Vec<ObjectId> = (kept.iter().copied())
                    .filter(|card| all().any(|dealt| dealt == *card))
                    .collect();
                let new: Vec<ObjectId> = all().filter(|card| !order.contains(card)).collect();
                order.extend(new);
                TrayKind::Fan { order }
            }
        };
        Held {
            piles: piles.iter().map(|pile| pile.to_vec()).collect(),
            rooms: self.rooms[..self.count]
                .iter()
                .map(|room| room.map(usize::from))
                .collect(),
            kind,
            symbol: self.symbol,
            turned: self.turned[..self.count].to_vec(),
        }
    }

    /// Whether the piles are held up as the library and the hand a put-back takes cards from
    /// and puts them on, rather than in boxes.
    #[must_use]
    pub fn put_back(&self) -> bool {
        self.kind == Kind::PutBack
    }

    /// Whether the piles are a scry's, held up in one row with the library's back between
    /// them, the bottom's cards at its left and the top's at its right.
    #[must_use]
    pub fn scry(&self) -> bool {
        self.kind == Kind::Scry
    }
}

/// Makes what the table shows for the prompt `shown` replace what it showed for `was`, as one
/// beat, as the web interface's `#mark` plays it: the spans `was` drew (`spans`) and `shown`
/// does not end, then the tray lifts the cards of `shown` (sorted, where a tray was up already)
/// or lets those of `was` go, then the spans new in `shown` begin. Allocates nothing.
pub(super) fn own<'s, I>(
    shown: Option<Shown<'s>>,
    was: Option<Shown<'s>>,
    spans: impl Fn(Option<Shown<'s>>) -> I,
    steps: &mut Steps,
) where
    I: Iterator<Item = Span>,
{
    end_spans(&spans, shown, was, steps);
    lift(shown, was, steps);
    begin_spans(&spans, shown, was, steps);
}

/// Lifts the cards `shown` holds up into the tray (sorted, where a tray was up already) or
/// lets those `was` held go, as one step of `steps`, where the two hold up different cards.
pub(super) fn lift<'s>(shown: Option<Shown<'s>>, was: Option<Shown<'s>>, steps: &mut Steps) {
    let piles = |prompt: Option<Shown<'s>>| {
        prompt
            .filter(|shown| !shown.browser_hidden)
            .and_then(|shown| Piles::of(shown.prompt))
    };
    let (now, then) = (piles(shown), piles(was));
    if now != then {
        steps.tray(if now.is_none() {
            OwnStep::TrayLetGo
        } else {
            OwnStep::TrayLifts {
                sorted: then.is_some(),
            }
        });
    }
}

/// Each mark `prompt` sends, as the table draws it.
pub(super) fn marks(prompt: Option<Shown<'_>>) -> impl Iterator<Item = Span> + '_ {
    (prompt.into_iter()).flat_map(|shown| mark_spans(shown.prompt))
}

/// The least space between the two words for a row's ends.
pub(super) const ENDS_GAP: f32 = space::M;

/// The session's words for the left and right ends of a row the tray holds up (`words.piles`),
/// written in `style` at the two ends of a strip `width` wide whose top left corner is `at`.
pub(super) fn ends(
    piles: &[Msg; 2],
    words: &Words,
    at: Vec2,
    width: f32,
    style: TypeStyle,
) -> Element {
    let piles = piles.each_ref().map(|pile| words.format(pile));
    let word = |words: &str| {
        text(words)
            .style(style)
            .color(color::HEADING)
            .min_width(0.0)
            .fit(true)
    };
    let mut ends = row()
        .name("ends")
        .width(width)
        .gap(ENDS_GAP)
        .justify_content(Justify::SpaceBetween);
    ends = ends.child(word(&piles[0])).child(word(&piles[1]));
    ends.anchor = Some(Anchor::Point(at, Vec2::ZERO));
    ends
}
