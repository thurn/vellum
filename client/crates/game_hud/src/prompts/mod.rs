//! The prompt bar and the features that present each session prompt shape.

#[macro_use]
mod feature;
pub mod bar;
pub mod candidates;
pub mod catalog;
mod declare;
mod divide;
pub use divide::SHARE_AMOUNT;
mod mode;
mod number;
pub mod order;
mod pay;
mod pick;
pub mod router;
pub mod slider;
mod split;

pub mod throw;
mod tray;
mod yes_no;

pub use candidates::Candidates;
pub use catalog::Catalog;
pub use declare::Declare;
pub use divide::Divide;
pub use feature::{Command, Inputs, Mounted};
pub use mode::Mode;
pub use number::Number;
pub use order::Order;
pub use pay::Pay;
pub use pick::Pick;
pub use split::Split;
pub(crate) use split::headings as chooser_headings;
pub use throw::Throw;
pub use yes_no::YesNo;

use vellum_protocol::prompt::{
    ButtonId, ButtonKind, Marked, PartName, PlaceName, PromptButton, PromptView, Purpose, ShapeBody,
};
use vellum_protocol::protocol::{ObjectId, PlayerView, Side, ZoneName};
use vellum_protocol::script::{Arrow, Mark, OwnStep, OwnTimings, StepTiming, Subject, Verb};

pub use bar::title as prompt_title;

/// The cards of a library split move to the tray. Permanents keep their places on the table.
#[must_use]
pub fn separates_permanents(prompt: &PromptView) -> bool {
    (prompt.is(Purpose::SeparateRevealed) || prompt.is(Purpose::BlockerPile))
        && prompt
            .from
            .is_some_and(|from| from.zone == ZoneName::Battlefield)
}

/// The names of the containers that a prompt's own controls are drawn in: the prompt bar and
/// its dock, the ways of a mode, the entries of a catalog and its search panel, and the row of
/// an order. A probe that tells the prompt's controls from the rest of the screen reads these,
/// so a renamed or new container changes what it reads too.
pub const PARTS: [&str; 7] = [
    bar::NAME,
    bar::DOCK,
    mode::WAYS,
    catalog::NAME,
    catalog::SEARCH_PANEL,
    order::NAME,
    throw::NAME,
];
pub use tray::{Piles, ordered_cards};

use crate::hud::HudIn;
use game_play::light::{ArrowSpan, Lit, MarkSpan, Span};
use game_play::verbs::Interval;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use kit_base::tokens::space;
use kit_ui::element::Element;
use kit_ui::input::FaceId;

/// A prompt as the table shows it: its state, and whether the pointer is on the button that
/// shows what the prompt would tap, such as a payment's Auto Pay (`shows`). The web interface
/// keeps the second as `usePaying` in `ui/src/stage/PromptBar.tsx`. `source` is the spell or
/// ability the decision is for (`DecisionView::source`), which a target's arrow comes from;
/// `view` the latest view, which says where each object lies; `carried` the card the
/// pointer carries out of the hand, whose payment's taps the table outlines; and `browsing`
/// whether the viewer's graveyard lies open, so that its pile is not there to outline.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub prompt: &'a PromptView,
    pub suggesting: bool,
    /// Whether the player has put the tray away to inspect the battlefield.
    pub(super) browser_hidden: bool,
    pub source: Option<ObjectId>,
    pub view: Option<&'a PlayerView>,
    pub carried: Option<ObjectId>,
    /// Whether the viewer's graveyard is open in the pile viewer.
    pub browsing: bool,
}

impl Shown<'_> {
    /// Where the object in `slot` lies in the latest view, if it shows it.
    fn zone_of(&self, slot: ObjectId) -> Option<ZoneName> {
        let view = self.view?;
        (view.objects.iter())
            .find(|object| object.slot == slot)
            .map(|object| object.zone)
    }
}

pub(crate) fn stage_rect(input: &HudIn) -> kit_base::geometry::Rect {
    input.profile.fitted_stage().map_or(
        kit_base::geometry::Rect {
            width: input.window.size.width,
            height: input.window.size.height,
            ..Default::default()
        },
        |(stage, _)| stage,
    )
}

/// The tray shade (`.stage-tray`), which the pointer goes through.
fn shade(input: &HudIn) -> Element {
    let stage = stage_rect(input);
    let mut shade = kit_ui::element::column()
        .name("shade")
        .width(stage.width)
        .height(stage.height)
        .background(kit_base::tokens::color::TRAY_SHADE)
        .passes(true);
    shade.anchor = Some(kit_ui::element::Anchor::Point(
        glam::Vec2::new(stage.x, stage.y),
        glam::Vec2::ZERO,
    ));
    shade
}

/// The yes/no tray's shade belongs above the HUD. Its card and buttons draw above it.
pub(crate) fn question_shade(input: &HudIn) -> Option<Element> {
    let prompt = input.prompt?;
    if input.browser_hidden || !matches!(prompt.body, ShapeBody::YesNo { .. }) || !holds_up(prompt)
    {
        return None;
    }
    let mut shade = shade(input).waits();
    shade.layer_depth = kit_ui::element::LayerDepth::Dimming;
    Some(shade)
}

/// The faces the open prompt shows in the flat layer at full size, which the client asks for
/// at full size (`Faces::want_full`): those of the ways to use a card (`choose`).
#[must_use]
pub fn faces(input: &HudIn) -> Vec<FaceId> {
    input
        .prompt
        .filter(|_| !input.browser_hidden)
        .map_or_else(Vec::new, |prompt| {
            if let ShapeBody::Throw { mat, .. } = &prompt.body {
                throw::faces(input, mat)
                    .flatten()
                    .chain([game_table::faces::CARD_BACK])
                    .collect()
            } else if let Some(selection) = modal_selection(prompt) {
                mode::modal_faces(prompt, selection, input)
                    .into_iter()
                    .flatten()
                    .collect()
            } else {
                mode::way_faces(prompt, input).flatten().collect()
            }
        })
}

/// Whether `prompt` lists what it asks about over the table on a shade of its own, so that the
/// table under it takes no press, as the web interface's `coversTable` in
/// `ui/src/stage/prompt.ts` has it for an order's waiting triggers, a catalog's entries, and a
/// card's ways to use it. A prompt that holds cards up in its tray covers the table through the
/// tray (`Table::pressable`).
#[must_use]
pub fn covers_table(prompt: &PromptView) -> bool {
    matches!(
        prompt.body,
        ShapeBody::Order { .. } | ShapeBody::Catalog { .. } | ShapeBody::Throw { .. }
    ) || ways(prompt).next().is_some()
        || modal_selection(prompt).is_some()
}

/// Whether `prompt` holds cards up in its tray, over a shaded table.
#[must_use]
pub fn holds_up(prompt: &PromptView) -> bool {
    Piles::of(prompt).is_some()
}

/// Whether the player can put the chooser aside to view the battlefield.
#[must_use]
pub fn has_browser(prompt: &PromptView) -> bool {
    holds_up(prompt)
        || ways(prompt).next().is_some()
        || modal_selection(prompt).is_some()
        || matches!(prompt.purpose, Purpose::CardName | Purpose::CardNameOfKind)
}

/// The pile that a prompt with no browser up offers to browse, by an enabled button for its zone,
/// as forage's question does the player's graveyard (`fsCskc9PJC4` 33:15.5). A click on the pile
/// presses the button.
#[must_use]
pub fn offered_pile(prompt: &PromptView) -> Option<(Side, ZoneName)> {
    if holds_up(prompt) {
        return None;
    }
    (prompt.buttons.iter()).find_map(|button| match button.id {
        ButtonId::ShowZone { player, zone } if button.enabled => Some((player, zone)),
        _ => None,
    })
}

/// Whether `prompt` picks a craft's materials on the table and offers cards of the graveyard among
/// them, which are picked in the pile viewer.
#[must_use]
pub fn picks_in_graveyard(prompt: &PromptView) -> bool {
    prompt.is(Purpose::ExileCost)
        // Champion's question is about permanents alone.
        && prompt.part == PartName::Pick
        && !prompt.about.is_empty()
        && matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty())
        && (prompt.from).is_some_and(|lies| lies.zone == ZoneName::Battlefield)
}

/// The card on top of the graveyard that a pick of a craft's materials offers beside the
/// battlefield, which the prompt names ([`PromptView::about`]). A click on the pile opens the
/// pile viewer, whose cards are picked as the permanents are (`92KeSu_ByBg` 21:33).
#[must_use]
pub(crate) fn picked_pile(prompt: &PromptView) -> Option<ObjectId> {
    let &top = prompt.about.first()?;
    // A card that wears a mark of its own needs no outline for its pile.
    (picks_in_graveyard(prompt)
        && !(prompt.marks.iter()).any(|marked| marked.on == Subject::Object { slot: top }))
    .then_some(top)
}

/// A modal chooser or a choice of a combat pile marks the permanent the player
/// may put the chooser aside to inspect.
#[must_use]
pub fn keeps_marks(prompt: &PromptView) -> bool {
    modal_selection(prompt).is_some()
        || matches!(
            &prompt.body,
            ShapeBody::Mode { piles, .. }
                if piles.first().is_some_and(|pile| pile.place == Some(PlaceName::LeftPile))
        )
}

fn modal_selection(prompt: &PromptView) -> Option<&vellum_protocol::prompt::ModeSelection> {
    match &prompt.body {
        ShapeBody::Mode {
            selection: Some(selection),
            ..
        } if !selection.options.is_empty() => Some(selection),
        _ => None,
    }
}

/// Whether the pointer on `button` of `prompt`, or a touch held on it, shows what the prompt
/// would tap: a payment's Auto Pay, or the yes of a question whose yes pays a cost. The web
/// interface's `shows` in `ui/src/stage/PromptBar.tsx` says the same.
#[must_use]
pub fn shows(prompt: &PromptView, button: ButtonId) -> bool {
    match prompt.body {
        ShapeBody::Pay { .. } => pay::shows(button),
        ShapeBody::YesNo { .. } => yes_no::shows(prompt, button),
        _ => false,
    }
}

/// Whether the table shows anything of `prompt`: every prompt but what the opening screen
/// asks, who plays first and whether to keep a hand, as the web's `onTable`
/// (`ui/src/stage/prompt.ts`) has it.
pub(super) fn on_table(prompt: &PromptView) -> bool {
    !(prompt.is(Purpose::PlayOrDraw) || prompt.is(Purpose::Mulligan))
}

/// The buttons of `prompt` that are the ways to use a card (a mode of purpose `act`): each
/// offered way and each unavailable ability or face; or the captioned cast of a cast offer.
/// These stand over the table (`Mode`), not in the prompt bar.
pub fn ways(prompt: &PromptView) -> impl Iterator<Item = &PromptButton> {
    let beside = unlocks_beside(prompt);
    // The ways to use a card; and an offered cast whose way has a caption ("Cast With" over
    // "Miracle {W}"), drawn as the same chooser with that one card while its decline stays in
    // the bar.
    let (act, captioned) = match &prompt.body {
        ShapeBody::Mode { displays, .. } => (
            prompt.is(Purpose::Act),
            if prompt.is(Purpose::CastOffer)
                || prompt.is(Purpose::CastEncodedCopy)
                || prompt.is(Purpose::Madness)
            {
                &displays[..]
            } else {
                &[]
            },
        ),
        _ => (false, &[][..]),
    };
    prompt.buttons.iter().filter(move |button| {
        let way = matches!(
            button.id,
            ButtonId::Option { .. } | ButtonId::Ability { .. } | ButtonId::Face { .. }
        );
        way && !beside && (act || captioned.iter().any(|display| display.button == button.id))
    })
}

/// Whether `prompt` asks the player to choose one of two piles, each with its own button under it.
pub(crate) fn chooses_pile(prompt: &PromptView) -> bool {
    matches!(&prompt.body, ShapeBody::Mode { piles, .. } if !piles.is_empty())
}

/// The one button that `prompt` puts forward, which a key that confirms presses. Both buttons of
/// a choice between two piles are drawn as primary, and no key chooses one for the player.
#[must_use]
pub fn forward_button(prompt: &PromptView) -> Option<&PromptButton> {
    (prompt.buttons.iter()).find(|button| button.primary && !chooses_pile(prompt))
}

/// Whether `prompt` asks only which door of a Room to unlock. Its buttons stand beside the Room,
/// which stays in view with the rest of the table, and a press elsewhere closes them.
#[must_use]
pub fn unlocks_beside(prompt: &PromptView) -> bool {
    let mut others = (prompt.buttons.iter()).filter(|button| button.id != ButtonId::Decline);
    prompt.is(Purpose::Act)
        && others
            .next()
            .is_some_and(|button| button.kind == ButtonKind::Unlock)
        && others.all(|button| button.kind == ButtonKind::Unlock)
}

/// The buttons of `prompt` that belong in the action dock. Ways and zone tabs have their
/// own controls, as do the piles a player chooses between and the mana wheel's decline. A regular mulligan is hidden when a
/// free mulligan is offered, told apart by each button's `kind` rather than its words.
pub fn bar_buttons(prompt: &PromptView) -> impl Iterator<Item = &PromptButton> {
    let has_free_mulligan = prompt.is(Purpose::Mulligan)
        && (prompt.buttons.iter()).any(|button| button.kind == ButtonKind::FreeMulligan);
    let inline_decline = catalog::inline_decline(prompt).map(|button| button.id);
    (prompt.buttons.iter())
        .filter(|button| !(chooses_pile(prompt) && matches!(button.id, ButtonId::Option { .. })))
        .filter(|button| !ways(prompt).any(|way| way.id == button.id))
        .filter(|button| !(unlocks_beside(prompt) && button.kind == ButtonKind::Unlock))
        .filter(|button| !matches!(button.id, ButtonId::ShowZone { .. }))
        .filter(move |button| Some(button.id) != inline_decline)
        .filter(move |button| !(has_free_mulligan && button.kind == ButtonKind::Mulligan))
}

/// Begins and ends the marks and arrows on the table that the client draws itself for the
/// prompt `shown`, which was `was` before (none when it has just opened), as one beat of
/// `steps`. `shown` is none when the prompt `was` has closed, which ends what it drew. Where
/// the two are of different shapes, the shape of `was` ends what it drew and then the shape of
/// Shifts `area`'s left edge right of the open desktop game log panel when they overlap
/// vertically, shrinking its width to keep the same right edge.
pub(super) fn clear_of_log(mut area: Rect, log_panel: Option<Rect>) -> Rect {
    if let Some(panel) = log_panel
        && panel.y < area.bottom()
        && area.y < panel.bottom()
    {
        let clear_left = panel.right() + space::M;
        if clear_left > area.x {
            let right = area.right();
            area.x = clear_left;
            area.width = (right - clear_left).max(0.0);
        }
    }
    area
}

/// Moves `area`'s edges off the incoming combat damage badges that show, so that no button or
/// line of a prompt's panel is drawn over a badge's text: the opponent's badge on the rim of
/// their orb at the top of the table, and the viewer's at the bottom. Where the badge stands
/// inside the panel's top or bottom band, that edge moves to the badge's far edge. A badge is
/// out of the way of a panel that does not reach it.
pub(super) fn clear_of_badges(mut area: Rect, input: &HudIn) -> Rect {
    let Some(view) = input.view else {
        return area;
    };
    let profile = input.profile;
    let measure = (input.window.safe_area.top, input.data.hud.incoming.line);
    if game_play::hud::counts::incoming(view, Side::OPPONENT).is_some() {
        let (top, bottom) = crate::hud::players::incoming_span(Side::OPPONENT, profile, measure);
        let clear = bottom + space::S;
        if area.y < clear && area.bottom() > top {
            area.height = (area.bottom() - clear).max(0.0);
            area.y = clear;
        }
    }
    if game_play::hud::counts::incoming(view, Side::YOU).is_some() {
        let (top, _) = crate::hud::players::incoming_span(Side::YOU, profile, measure);
        let clear = top - space::S;
        if area.bottom() > clear {
            area.height = (clear - area.y).max(0.0);
        }
    }
    area
}

/// `shown` draws.
pub fn own(shown: Option<Shown>, was: Option<Shown>, steps: &mut Steps) {
    let showing = |prompt: &Shown| on_table(prompt.prompt);
    let (shown, was) = (shown.filter(showing), was.filter(showing));
    let shape = |prompt: Option<Shown>| prompt.and_then(|prompt| prompt.prompt.body.shape());
    if was.is_some() && shown.is_some() && shape(was) != shape(shown) {
        own_shape(None, was, steps);
        own_shape(shown, None, steps);
    } else {
        own_shape(shown, was, steps);
    }
}

/// `own` for a `shown` and `was` of one shape.
fn own_shape(shown: Option<Shown>, was: Option<Shown>, steps: &mut Steps) {
    let Some(body) = shown.or(was).map(|shown| &shown.prompt.body) else {
        return;
    };
    match body {
        ShapeBody::Pick { .. } => Pick::own(shown, was, steps),
        ShapeBody::Candidates => Candidates::own(shown, was, steps),
        ShapeBody::Split { .. } => Split::own(shown, was, steps),
        ShapeBody::Order { .. } => Order::own(shown, was, steps),
        ShapeBody::Pay { .. } => Pay::own(shown, was, steps),
        ShapeBody::Throw { .. } => {}
        ShapeBody::Declare { .. } => Declare::own(shown, was, steps),
        ShapeBody::YesNo { .. } => YesNo::own(shown, was, steps),
        ShapeBody::Number { .. } => Number::own(shown, was, steps),
        ShapeBody::Mode { .. } => Mode::own(shown, was, steps),
        ShapeBody::Catalog { .. } => Catalog::own(shown, was, steps),
        ShapeBody::Divide { .. } => Divide::own(shown, was, steps),
    }
}

/// Makes the marks on the table those of `shown` where they were those of `was`: the marks
/// `was` had and `shown` has not end, then the tray lifts the cards `shown` holds up or lets
/// those of `was` go (`tray::lift`), then the marks new in `shown` begin, one after another in one
/// beat, as the web interface's `#mark` in `ui/src/stage/prompt.ts` plays them. A step is
/// played for each mark as the session sent it, so that both clients' timelines hold the same
/// steps. `look` gives the mark the table draws for each of a prompt's marks, or none where it
/// draws none, as the web stage's styles draw a mark by the prompt's state (`data-pay` in
/// `ui/src/stage/stage.css`): what a mark's step begins or ends is the mark as drawn. Where
/// only the look of a mark changed (the pointer came onto Auto Pay), the web plays no step and
/// its styles change at once, so the table's spans change at once too. Allocates nothing.
fn marks<'a>(
    shown: Option<Shown<'a>>,
    was: Option<Shown<'a>>,
    look: &impl Fn(Shown, Marked) -> Option<Mark>,
    steps: &mut Steps,
) {
    let has = |prompt: Option<Shown<'a>>, marked: &Marked| sent(prompt).any(|then| then == marked);
    let spans = |prompt| drawn(prompt, look);
    let looked = |prompt: Option<Shown<'a>>, marked: Marked| {
        let mark = look(prompt?, marked)?;
        Some(Span::Mark(MarkSpan {
            mark,
            on: marked.on,
        }))
    };
    let draws = |prompt, span: &Span| spans(prompt).any(|now| Span::Mark(now) == *span);
    for &marked in sent(was).filter(|marked| !has(shown, marked)) {
        let span = looked(was, marked);
        let over = steps.next(OwnStep::MarkEnds, Verb::Mark, span.as_ref());
        if let Some(span) = span.filter(|span| !draws(shown, span)) {
            steps.lit.end(&span, over);
        }
    }
    tray::lift(shown, was, steps);
    for &marked in sent(shown).filter(|marked| !has(was, marked)) {
        let step = OwnStep::MarkBegins { mark: marked.mark };
        let over = steps.next(step, Verb::Mark, None);
        if let Some(span) = looked(shown, marked).filter(|span| !draws(was, span)) {
            steps.lit.begin(span, over);
        }
    }
    let at_once = Interval {
        from: steps.now,
        to: steps.now,
    };
    for &marked in sent(shown).filter(|marked| has(was, marked)) {
        let (then, now) = (looked(was, marked), looked(shown, marked));
        if then == now {
            continue;
        }
        if let Some(span) = then.filter(|span| !draws(shown, span)) {
            steps.lit.end(&span, at_once);
        }
        if let Some(span) = now.filter(|span| !draws(was, span)) {
            steps.lit.begin(span, at_once);
        }
    }
}

/// The marks the session sent with `prompt`.
fn sent(prompt: Option<Shown<'_>>) -> impl Iterator<Item = &Marked> {
    prompt
        .into_iter()
        .flat_map(|shown| shown.prompt.marks.iter())
}

/// Ends each span that `spans` gives for `was` and not for `shown`, an arrow by `ArrowEnds` and
/// anything else by `MarkEnds`, one after another in the beat of `steps`, as the web
/// interface's `#mark` in `ui/src/stage/prompt.ts` ends them. Allocates nothing.
fn end_spans<'a, I: Iterator<Item = Span>>(
    spans: impl Fn(Option<Shown<'a>>) -> I,
    shown: Option<Shown<'a>>,
    was: Option<Shown<'a>>,
    steps: &mut Steps,
) {
    for span in spans(was).filter(|span| !spans(shown).any(|now| now == *span)) {
        let (step, verb) = match span {
            Span::Arrow(_) => (OwnStep::ArrowEnds, Verb::Point),
            _ => (OwnStep::MarkEnds, Verb::Mark),
        };
        let over = steps.next(step, verb, Some(&span));
        steps.lit.end(&span, over);
    }
}

/// Begins each arrow and mark that `spans` gives for `shown` and not for `was`, one after
/// another in the beat of `steps`, as `#mark` begins them. Allocates nothing.
fn begin_spans<'a, I: Iterator<Item = Span>>(
    spans: impl Fn(Option<Shown<'a>>) -> I,
    shown: Option<Shown<'a>>,
    was: Option<Shown<'a>>,
    steps: &mut Steps,
) {
    for span in spans(shown).filter(|span| !spans(was).any(|then| then == *span)) {
        let (step, verb) = match span {
            Span::Arrow(ArrowSpan { arrow, .. }) => (OwnStep::ArrowBegins { arrow }, Verb::Point),
            Span::Mark(MarkSpan { mark, .. }) => (OwnStep::MarkBegins { mark }, Verb::Mark),
            _ => continue,
        };
        let over = steps.next(step, verb, None);
        steps.lit.begin(span, over);
    }
}

/// Each of `prompt`'s marks as a span.
fn mark_spans(prompt: &PromptView) -> impl Iterator<Item = Span> + '_ {
    prompt.marks.iter().map(|marked| {
        Span::Mark(MarkSpan {
            mark: marked.mark,
            on: marked.on,
        })
    })
}

/// An arrow from the spell or ability that asks to each target the prompt `shown` marks, where
/// the table shows an arrow to it once the spell is cast: a permanent or a player, as the web
/// interface's `#mark` in `ui/src/stage/prompt.ts` draws one for each `AIMED` mark. None where
/// the source is not on the table.
fn target_arrows(shown: Shown<'_>) -> impl Iterator<Item = Span> + '_ {
    let source = shown.source.filter(|&slot| shown.zone_of(slot).is_some());
    shown.prompt.marks.iter().filter_map(move |marked| {
        let arrow = match marked.mark {
            Mark::FriendlyTarget => Arrow::FriendlyTarget,
            Mark::HostileTarget => Arrow::HostileTarget,
            _ => return None,
        };
        let there = match marked.on {
            Subject::Player { .. } => true,
            Subject::Object { slot } => shown.zone_of(slot) == Some(ZoneName::Battlefield),
            Subject::Ability { .. } => false,
        };
        let from = Subject::Object { slot: source? };
        there.then_some(Span::Arrow(ArrowSpan {
            arrow,
            from,
            to: marked.on,
            lane: 0,
        }))
    })
}

/// The marks the table draws for `prompt`'s, by `look`.
fn drawn<'a>(
    prompt: Option<Shown<'a>>,
    look: &'a impl Fn(Shown, Marked) -> Option<Mark>,
) -> impl Iterator<Item = MarkSpan> + 'a {
    prompt.into_iter().flat_map(move |prompt| {
        (prompt.prompt.marks.iter()).filter_map(move |&marked| {
            look(prompt, marked).map(|mark| MarkSpan {
                mark,
                on: marked.on,
            })
        })
    })
}

/// The steps a prompt makes itself in one call of `own`, played as one beat from `now`, in
/// nanoseconds since the client started, on the spans of `lit`, each timed by the session's
/// entry for its shape in `timings` (at once, taking no time, where it gave none). A beat is
/// laid out as `beat::lay` lays a script's: a step begins its delay after its turn comes and
/// never before the step before it, the next step's turn comes a stagger after, and a step
/// that ends a span waits until the span has stood whole for its hold. None of these steps
/// moves anything, plays `with` the step before it or waits for the table, so the rest of
/// `beat::lay` has nothing to do here. Where `record` is given, each step is written to its
/// list with its view.
pub struct Steps<'a> {
    lit: &'a mut Lit,
    timings: &'a OwnTimings,
    now: u64,
    /// When the next step's turn comes and when the last step began, in milliseconds.
    turn: f64,
    from: f64,
    played: usize,
    record: Option<(usize, &'a mut Vec<OwnRecord>)>,
    /// The tray's step, if one of the steps lifts the prompt's cards into its tray or lets them
    /// go: its shape, when it plays, and its curve. The client moves the cards (`Table::lift`).
    tray: Option<(OwnStep, Interval, Curve)>,
    browser_motion_ms: Option<u32>,
}

/// One step a prompt made itself, as the timeline prints it: the number of views the client
/// had been given when it played, its beat and its place in it, its verb, the timing the
/// session gave it, if any, and when it began and ended, in nanoseconds from the start of its
/// beat. A closed prompt's tray letting its cards go is the exception: it is written under the
/// view whose script answered the prompt, first in the beat of that script it plays in, with
/// times on that script's clock (`Show::place_let_go`).
#[derive(Clone, Debug, PartialEq)]
pub struct OwnRecord {
    pub view: usize,
    pub beat: usize,
    pub index: usize,
    pub verb: Verb,
    pub timing: Option<StepTiming>,
    pub from: u64,
    pub to: u64,
}

/// Nanoseconds in a millisecond.
#[allow(clippy::cast_lossless, reason = "`From` is not `const`")]
const NS_PER_MS: f64 = kit_base::tokens::ratio::NANOS_PER_MS as f64;

impl<'a> Steps<'a> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a client's clock stays far below 2^52 nanoseconds"
    )]
    pub fn new(
        lit: &'a mut Lit,
        timings: &'a OwnTimings,
        now: u64,
        record: Option<(usize, &'a mut Vec<OwnRecord>)>,
    ) -> Self {
        let at = now as f64 / NS_PER_MS;
        Self {
            lit,
            timings,
            now,
            turn: at,
            from: at,
            played: 0,
            record,
            tray: None,
            browser_motion_ms: None,
        }
    }

    /// The beat's next step lifts the prompt's cards into its tray, or lets them go: `step` is
    /// `TrayLifts` or `TrayLetGo`.
    fn tray(&mut self, step: OwnStep) {
        let over = self.next(step, Verb::Lift, None);
        let curve = (self.timings.entries.iter())
            .find(|entry| entry.step == step)
            .map_or(Curve::EASE_OUT, |entry| {
                game_play::named_curve(entry.timing.curve)
            });
        self.tray = Some((step, over, curve));
    }

    /// The tray's step, if the beat has one (`tray`).
    #[must_use]
    pub fn tray_step(&self) -> Option<(OwnStep, Interval, Curve)> {
        self.tray
    }

    /// When the next step, of the shape `step`, plays, in nanoseconds since the client started;
    /// `ends` is the span it ends, if it ends one.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "times are positive and far below 2^52 nanoseconds"
    )]
    fn next(&mut self, step: OwnStep, verb: Verb, ends: Option<&Span>) -> Interval {
        let timing = (self.timings.entries.iter())
            .find(|entry| entry.step == step)
            .map(|entry| &entry.timing);
        // The toggle moves an existing chooser between its pile and tray in about 150 ms
        // (9-iWvWANENU 34:27.74 and 34:30.07), independently of the prompt's opening timing.
        let browser_ms = self
            .browser_motion_ms
            .filter(|_| verb == Verb::Lift)
            .map(f64::from);
        let over = if let Some(ms) = browser_ms {
            Interval {
                from: self.now,
                to: self.now + (ms * NS_PER_MS) as u64,
            }
        } else if let Some(timing) = timing {
            let held = timing
                .hold
                .zip(ends.and_then(|span| self.lit.whole_since(span)))
                .map_or(f64::NEG_INFINITY, |(hold, since)| since / NS_PER_MS + hold);
            self.from = self.from.max(self.turn.max(held) + timing.delay);
            self.turn += timing.stagger;
            Interval {
                from: (self.from * NS_PER_MS) as u64,
                to: ((self.from + timing.duration) * NS_PER_MS) as u64,
            }
        } else {
            let at = (self.from * NS_PER_MS) as u64;
            Interval { from: at, to: at }
        };
        if let Some((view, record)) = &mut self.record {
            record.push(OwnRecord {
                view: *view,
                beat: 0,
                index: self.played,
                verb,
                timing: timing.cloned().map(|mut timing| {
                    if let Some(ms) = browser_ms {
                        timing.duration = ms;
                        timing.delay = 0.0;
                    }
                    timing
                }),
                from: over.from.saturating_sub(self.now),
                to: over.to.saturating_sub(self.now),
            });
        }
        self.played += 1;
        over
    }
}
