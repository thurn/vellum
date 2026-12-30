//! The inspector, which shows the card under the pointer at full size beside the table, with
//! what its face cannot say beneath it: a port of the web interface's `InspectAt` and
//! `inspectorPlace` (`ui/src/game/Inspector.tsx`) and its `Inspect` panel
//! (`ui/src/game/Piles.tsx`), with the state the web's `Look` (`ui/src/game/Look.tsx`) draws on
//! a card on the stack.
//!
//! The client shows it as a float of the flat layer (`floats::INSPECTOR`) rather than as a piece
//! of the game screen, so that it stands over the table whether a prompt is open or not and
//! never moves the prompt bar. It lets the pointer through, as the web's `.inspect` has
//! `pointer-events: none`, so the card under it stays hovered.
//!
//! Its geometry comes from `table.inspector` in the layout profile. The stage here is as tall as the window and as wide as the
//! window's shape makes it, as the tray's is (`table::tray`), and a place on it is turned into
//! logical points of the window.

use game_table::words::Words;
use kit_base::data::profiles::SlotName;
use vellum_messages::Msg;

use glam::Vec2;
use vellum_protocol::protocol::{
    DesignationView, Facing, Keyword, ObjectId, ObjectView, PaidCost, PileSideView, PlayerView,
    RefusalView, SectorView, Side as SeatSide, StackItem, TargetRef, ZoneName,
};

use game_table::{
    faces::{FaceList, SplitFace, SplitPrint},
    profiles::Profile,
    table::HudAnchor,
};
use kit_base::data::Card;
use kit_base::data::profiles::Inspector;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Direction, Element, column, floats, row, text};
use kit_ui::input::{FaceId, Rect};
use kit_ui::layout::{FloatLook, Layer};
use kit_ui::widgets::tip_label;

/// Shows the public protection and waiting damage effects of the player on `side` in the
/// inspector's float. Protection from everything is named rather than a lesser one beside it.
pub(super) fn show_player_protection(
    layer: &mut Layer,
    profile: Profile<'_>,
    side: SeatSide,
    view: &PlayerView,
    words: &Words,
) {
    let protection = view
        .players
        .at(side)
        .designations
        .iter()
        .find_map(|shown| Some((shown.title(), shown.protection_reminder()?)));
    let mut damage = view
        .damage_effects
        .iter()
        .filter(|effect| effect.protected == Some(TargetRef::Player { player: side }))
        .peekable();
    let compact = profile.size_class() == kit_base::data::profiles::SizeClass::Compact;
    let mut tip = if compact && damage.peek().is_none() {
        let Some((title, _)) = protection else { return };
        tip_label(title.to_owned()).name(title)
    } else {
        let mut panel = tip_label(String::new()).width(size::PROTECTION_TIP_WIDTH);
        panel.role = Role::Region;
        panel.text = None;
        panel.style.direction = Direction::Column;
        let inner = size::PROTECTION_TIP_WIDTH - 2.0 * size::TIP_PADDING_X;
        if let Some((title, reminder)) = protection {
            panel = panel.child(text(title).style(type_style::TIP).color(color::TEXT));
            if !compact {
                panel = panel.child(
                    text(reminder)
                        .style(type_style::TIP)
                        .color(color::TEXT_DIM)
                        .width(inner),
                );
            }
        }
        panel.children(damage.enumerate().map(|(index, effect)| {
            let line = words.format(&effect.line);
            text(&line)
                .style(type_style::TIP)
                .color(color::TEXT)
                .width(inner)
                .name(&(index.to_string() + &line))
        }))
    };
    let units = profile.data().play.life.orb_scale;
    let gap = crate::art::orb::MARK_HALF * units + Vec2::splat(space::S);
    let window = profile.window().size;
    let phase_clearance = size::STEPS_WIDTH / 2.0 + space::S;
    // Put the compact tip away from the battlefield so it clears the targeting question.
    // Every opponent's orb stands where the two-player table's opponent's does.
    let side = if side == SeatSide::YOU {
        SeatSide::YOU
    } else {
        SeatSide::OPPONENT
    };
    let (align, offset) = match (compact, side) {
        (true, _) if window.width > window.height => (Vec2::new(0.0, 0.5), Vec2::X * gap.x),
        (false, _)
            if window.width / 2.0 >= phase_clearance + size::PROTECTION_TIP_WIDTH + space::S =>
        {
            (Vec2::new(0.0, 0.5), Vec2::X * phase_clearance)
        }
        (compact, side) if compact != (side == SeatSide::YOU) => {
            (Vec2::new(0.5, 1.0), -Vec2::Y * gap.y)
        }
        _ => (Vec2::new(0.5, 0.0), Vec2::Y * gap.y),
    };
    tip.layer_depth = kit_ui::element::LayerDepth::Foreground;
    layer.float(floats::INSPECTOR, Some(tip.passes(true)));
    layer.anchor_float(
        floats::INSPECTOR,
        HudAnchor::Life(side).at(Vec2::ZERO, align, offset),
        FloatLook::default(),
    );
}

/// The card the pointer is over, which the inspector shows, and what decides where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Inspected {
    pub slot: ObjectId,
    /// The face it shows.
    pub face: FaceId,
    /// The middle of the card across the window, in logical points.
    pub x: f32,
    /// The top left of the projected box used when choosing the inspector slot.
    pub origin: Vec2,
    /// The boxes of the cards the open prompt marks, which the player may be about to pick and
    /// which the inspector keeps clear of where it can (the web's `keptClear`).
    pub targets: Vec<Rect>,
    /// A hash of the boxes of the flat layer's controls that the inspector would be drawn over,
    /// such as a pile viewer's close button or a step of the phase bar, which the inspector also
    /// keeps clear of where it can. The boxes themselves are passed to `CardInputs::new`; the
    /// hash says when they changed, so that the inspector is placed again.
    pub controls: u64,
    /// Why the open decision refused the click on it, while the pointer has stayed on it
    /// since (`Client::refuse_click`).
    pub refusal: Option<RefusalView>,
    /// The raised card in the hand fan only needs the words of its permission.
    pub(super) permission_tip: Option<super::permission::PermissionTip>,
}

/// The word at the permanent that holds its controller's opponents to sorcery speed: the web's
/// `TimingRefusal`.
pub(super) fn notice(words: &Words) -> Element {
    let label = words.format(&Msg::hud_remaining_sorcery_speed_only());
    let mut word = row()
        .name(&label)
        .background(color::TIMING_REFUSAL)
        .border((color::STAT_DOWN, 1.0))
        .radius(size::TIMING_REFUSAL_RADIUS)
        .passes(true)
        .child(text(&label).style(type_style::TIMING_REFUSAL));
    let (across, down) = (
        size::TIMING_REFUSAL_PADDING_X,
        size::TIMING_REFUSAL_PADDING_Y,
    );
    word.style.padding = [down, across, down, across];
    word
}

/// The inspector's corner radius, `.inspect`'s `border-radius`.
const RADIUS: f32 = size::INSPECTOR_RADIUS;

/// The card details and geometry used to build the inspector.
pub struct CardInputs<'a> {
    pub(super) inspected: &'a Inspected,
    pub(super) object: &'a ObjectView,
    damage: Vec<Msg>,
    name: &'a str,
    pub(super) data: Inspector,
    pub(super) area: Rect,
    pub(super) card: Card,
    taken: bool,
    log_toggle: Option<Rect>,
    extra_height: f32,
    pub(super) place: Placed,
    /// The widest the face may be, less than the panel only where the panel would otherwise be
    /// taller than the window ([`CardInputs::fit_height`]).
    pub(super) face_most: f32,
    costs: Option<(Option<u64>, &'a [PaidCost])>,
    printed: Option<[i32; 2]>,
    refused_by: Option<&'a str>,
    /// The card's other face, shown beside this one.
    other: Option<super::other::OtherFace<'a>>,
    /// The printed ∞ abilities of a permanent ([`infinity_lines`]), a paragraph each.
    infinity: Vec<&'a str>,
    /// The printed rules text of a face-up permanent.
    rules: Option<&'a str>,
    /// The object's current rules text, except that of a spell whose face already says it by
    /// dimming the lines it leaves out.
    changed_text: Option<&'a str>,
    common: Option<Msg>,
    /// The card is face down and has disguise, which the viewer who may look at it is told of.
    disguised: bool,
    /// The face is the whole of a split card whose halves are read with it lying on its side.
    pub(super) sideways: bool,
    words: &'a Words,
}

/// Inputs that affect the inspector's card panel.
#[derive(PartialEq)]
pub struct CardKey {
    inspected: Inspected,
    object: ObjectView,
    damage: Vec<Msg>,
    data: Inspector,
    area: Rect,
    card: Card,
    place: Placed,
    costs: Option<(Option<u64>, Vec<PaidCost>)>,
    printed: Option<[i32; 2]>,
    refused_by: Option<String>,
    other: Option<FaceId>,
    common: Option<Msg>,
}

impl<'a> CardInputs<'a> {
    #[must_use]
    pub fn new(
        (inspected, controls): (&'a Inspected, &[Rect]),
        profile: Profile,
        view: &'a PlayerView,
        faces: &'a FaceList,
        words: &'a Words,
    ) -> Option<Self> {
        let object = view
            .objects
            .iter()
            .find(|object| object.slot == inspected.slot)?;
        let hidden = object.printed_name().is_none();
        let name = (object.printed_name())
            .or_else(|| faces.get(inspected.face)?.names.first().map(String::as_str))?;
        let costs = view.stack_with_resolving().find_map(|item| match item {
            StackItem::Spell { slot, paid, .. } if *slot == object.slot => {
                let printed_cost = faces
                    .get(inspected.face)
                    .and_then(|face| face.text.mana_cost.as_deref());
                let x = game_art::faces::declared_x(
                    printed_cost,
                    game_art::faces::stack_spell_x(view, object.slot),
                );
                Some((x, paid.as_slice()))
            }
            _ => None,
        });
        let refused_by = refused_by(inspected, view);
        let other = super::other::of(object, faces);
        let rules = (object.zone == ZoneName::Battlefield && object.facing == Facing::Up)
            .then(|| faces.get(inspected.face)?.text.rules.as_deref())
            .flatten();
        let changed_text = object.text.as_deref().filter(|text| {
            object.zone != ZoneName::Stack
                || (faces.get(inspected.face))
                    .and_then(|face| face.text.rules.as_deref())
                    .is_none_or(|printed| !game_art::faces::dims_unused_lines(printed, text))
        });
        let disguised = super::note::is_disguised(object, faces.get(inspected.face));
        let infinity = rules
            .into_iter()
            .flat_map(str::lines)
            .filter(|paragraph| paragraph.starts_with('∞'))
            .collect();
        let data = profile.data().table.inspector?;
        let area = profile.slot(SlotName::Inspector)?.rect;
        let sideways = (faces.get(inspected.face)).is_some_and(|face| {
            matches!(face.split, Some(SplitFace::Whole(SplitPrint::Sideways, _)))
        });
        let card = if sideways {
            super::doors::lying(profile.card())
        } else {
            profile.card()
        };
        let taken = !view.stack.is_empty() || !inspected.targets.is_empty();
        // The log toggle can appear in the same frame as the inspector, before it has a box in
        // the previous frame. Reserve its profile position even on that first frame.
        let log_toggle = match super::super::log::Layout::for_profile(profile, false) {
            Some(super::super::log::Layout::Column { toggle, .. }) => Some(Rect {
                x: toggle.x,
                y: toggle.y,
                width: size::ICON_BUTTON,
                height: size::ICON_BUTTON,
            }),
            _ => None,
        };
        let fixed = fixed_rects(controls, log_toggle);
        let place = stage_place_with_extra(
            area,
            (data, card),
            (inspected.x, inspected.origin),
            taken,
            (&inspected.targets, &fixed),
            other.is_some(),
            0.0,
        );
        Some(Self {
            inspected,
            object,
            damage: super::note::damage(view, object.slot),
            name,
            data,
            area,
            card,
            taken,
            log_toggle,
            extra_height: 0.0,
            place,
            face_most: f32::INFINITY,
            costs,
            printed: if hidden {
                faces.get(inspected.face).and_then(|face| face.printed)
            } else {
                faces.printed_stats(object, name)
            },
            refused_by,
            other,
            infinity,
            rules,
            changed_text,
            common: super::colors::common(view, faces, inspected.face),
            disguised,
            sideways,
            words,
        })
    }

    pub(super) fn key(&self) -> CardKey {
        CardKey {
            inspected: self.inspected.clone(),
            object: self.object.clone(),
            damage: self.damage.clone(),
            data: self.data,
            area: self.area,
            card: self.card,
            place: self.place,
            costs: self.costs.map(|(x, paid)| (x, paid.to_vec())),
            printed: self.printed,
            refused_by: self.refused_by.map(str::to_owned),
            other: self.other_face(),
            common: self.common.clone(),
        }
    }

    pub(super) fn other_face(&self) -> Option<FaceId> {
        self.other.map(|other| other.face)
    }

    pub(super) fn corner(&self) -> Vec2 {
        self.inspected.origin + self.place.offset
    }

    pub(super) fn log_toggle(&self) -> Option<Rect> {
        self.log_toggle
    }

    pub(super) fn area(&self) -> Rect {
        self.area
    }

    pub(super) fn place(&self) -> Placed {
        self.place
    }

    pub(super) fn overlaps_clear(&self, rect: Rect, controls: &[Rect]) -> bool {
        let hits = |other: &Rect| {
            rect.x < other.right()
                && other.x < rect.right()
                && rect.y < other.bottom()
                && other.y < rect.bottom()
        };
        self.inspected.targets.iter().any(hits)
            || controls.iter().any(hits)
            || self.log_toggle.as_ref().is_some_and(hits)
    }

    pub(super) fn overflows_area(&self, rect: Rect) -> bool {
        rect.y < self.area.y || rect.bottom() > self.area.bottom()
    }

    /// Re-runs placement when the laid-out inspector is taller than the face-only estimate
    /// (because of rules text, progress or state lines) and therefore overlaps a control.
    pub(super) fn replace_for_height(&mut self, actual_height: f32, controls: &[Rect]) -> bool {
        let per_point = self.data.stage_height / self.area.height;
        let pad = self.data.pad / per_point;
        let inner = self.place.panel_width - 2.0 * pad;
        let base =
            inner * (self.card.height / self.card.width) + 2.0 * pad + self.data.artist / per_point;
        let extra = (actual_height - base).max(0.0);
        if extra <= self.extra_height {
            return false;
        }
        self.extra_height = extra;
        let fixed = fixed_rects(controls, self.log_toggle);
        let next = stage_place_with_extra(
            self.area,
            (self.data, self.card),
            (self.inspected.x, self.inspected.origin),
            self.taken,
            (&self.inspected.targets, &fixed),
            self.other.is_some(),
            self.extra_height,
        );
        if next == self.place {
            return false;
        }
        self.place = next;
        true
    }
}

/// The name of the permanent whose timing restriction refused the click on the inspected card.
fn refused_by<'a>(inspected: &Inspected, view: &'a PlayerView) -> Option<&'a str> {
    match &inspected.refusal {
        Some(RefusalView::Timing { by: Some(by) }) => view
            .objects
            .iter()
            .find(|object| object.slot == *by)
            .and_then(|object| object.name.as_deref()),
        _ => None,
    }
}

/// The fixed HUD controls the inspector keeps clear of, so the slot search never covers an
/// interactive button in preference to a battlefield card target.
fn fixed_rects(controls: &[Rect], log_toggle: Option<Rect>) -> Vec<Rect> {
    let mut fixed = Vec::with_capacity(controls.len() + usize::from(log_toggle.is_some()));
    fixed.extend_from_slice(controls);
    if let Some(toggle) = log_toggle {
        fixed.push(toggle);
    }
    fixed
}

/// The ∞ abilities the face prints, a line each: dim while the permanent does not have them, and
/// at full strength once it is harnessed ([CR 702.186b]): "“∞ — [Ability]” means “As long as this
/// permanent is harnessed, it has [ability].”"
///
/// [CR 702.186b]: https://yawgatog.com/resources/magic-rules/#R702186b
fn infinity_lines(input: &CardInputs<'_>, inner: f32) -> impl Iterator<Item = Element> {
    let harnessed = (input.object.designations).contains(&DesignationView::Harnessed);
    let ink = if harnessed {
        color::TEXT
    } else {
        color::TEXT_DIM
    };
    input.infinity.iter().map(move |line| {
        text(line)
            .style(type_style::BODY)
            .color(ink)
            .max_width(inner)
    })
}

/// The lines of `state`, each a text `inner` wide at most. A creature can hold the same granted
/// ability once for each source: when each player controls a permanent that grants it, the
/// creature has it twice, and each line is shown. Siblings must have distinct names, so the nth
/// repeat of a line is named with its number in front; the words on screen stay as they are.
fn state_lines(input: &CardInputs<'_>, inner: f32) -> Vec<Element> {
    let mut seen: Vec<(String, usize)> = Vec::new();
    state(input)
        .into_iter()
        .map(|line| {
            let times = if let Some((_, times)) = seen.iter_mut().find(|(said, _)| *said == line) {
                *times += 1;
                *times
            } else {
                seen.push((line.clone(), 1));
                1
            };
            let mut shown = text(&line)
                .style(type_style::BODY)
                .color(color::TEXT_DIM)
                .max_width(inner);
            if times > 1 {
                shown = shown.name(&(times.to_string() + &line));
            }
            shown
        })
        .collect()
}

/// The full-size face and its current state.
pub(super) fn inspector(input: &CardInputs<'_>) -> Element {
    let (inspected, name, place, data) = (input.inspected, input.name, input.place, input.data);
    let pad = data.pad / (data.stage_height / input.area.height);
    let inner = place.panel_width - 2.0 * pad;
    let face = super::face::centered(input, inner);
    let progress = input.object.condition_progress.iter().map(|fact| {
        column()
            .gap(space::S)
            .child(
                text(&fact.heading(&input.words.format(&fact.label)))
                    .style(type_style::BODY)
                    .max_width(inner),
            )
            .children((!fact.description.is_empty()).then(|| {
                text(&input.words.format(&fact.description))
                    .style(type_style::BODY)
                    .color(color::TEXT_DIM)
                    .max_width(inner)
            }))
            .children((!fact.items.is_empty()).then(|| {
                let items: Vec<String> = fact
                    .items
                    .iter()
                    .map(|item| input.words.format(item))
                    .collect();
                text(&items.join(", "))
                    .style(type_style::BODY)
                    .color(color::TEXT_DIM)
                    .max_width(inner)
            }))
    });
    let lines = state_lines(input, inner);
    let panel_name = if input.other.is_some() {
        name.to_owned()
    } else {
        format!("{name}, inspected")
    };
    let mut panel = column()
        .name(&panel_name)
        .width(place.panel_width)
        .padding(pad)
        .gap(space::S)
        .background(color::SURFACE_SUNK)
        .radius(RADIUS)
        .passes(true)
        .child(face)
        .children(progress)
        .children((input.object.private).then(|| super::note::private(inner, input.words)))
        .children((input.disguised).then(|| super::note::disguise(inner, input.words)))
        .children(infinity_lines(input, inner))
        .children(super::station::lines(input.object, input.rules, inner))
        .children(lines)
        .children(
            inspected
                .refusal
                .as_ref()
                .map(|reason| refusal(reason, input.refused_by, inner, input.words)),
        );
    if let Some(other) = input.other {
        let widths = (place.panel_width, pad, input.face_width());
        let original = super::other::panel(other, widths, input.card, input.words);
        let (first, second) = if place.on_left {
            (original, panel)
        } else {
            (panel, original)
        };
        let mut pair = row()
            .name(&format!("{name}, inspected"))
            .gap(space::S)
            .align_items(Align::Start)
            .passes(true)
            .child(first)
            .child(second);
        pair.layer_depth = kit_ui::element::LayerDepth::Foreground;
        return pair;
    }
    panel.layer_depth = kit_ui::element::LayerDepth::Foreground;
    panel
}

/// The line under the state that says why a click on the card was refused.
fn refusal(reason: &RefusalView, by: Option<&str>, inner: f32, words: &Words) -> Element {
    let words = words.format(&refusal_words(reason, by));
    let kind = ["Can't play", "Can't attack"][usize::from(reason.is_attack())];
    let mut line = row()
        .name(&format!("{kind}: {words}"))
        .justify_content(kit_ui::element::Justify::Center)
        .max_width(inner)
        .background(color::REFUSAL)
        .radius(size::REFUSAL_RADIUS)
        .child(
            text(&words)
                .style(type_style::REFUSAL)
                .color(color::STAT_DOWN),
        );
    let (x, y) = (size::REFUSAL_PADDING_X, size::REFUSAL_PADDING_Y);
    line.style.padding = [y, x, y, x];
    line
}

/// Why a card can't be played or a creature can't attack.
#[must_use]
pub fn refusal_words(reason: &RefusalView, by: Option<&str>) -> Msg {
    use RefusalView as R;
    match (reason, by) {
        (R::Timing { .. }, Some(by)) => {
            Msg::hud_inspector_refusal_timing_by(by.split(',').next().unwrap_or(by))
        }
        (R::Timing { .. }, None) => Msg::hud_inspector_refusal_timing(),
        (R::LandPlayed, _) => Msg::hud_inspector_refusal_land_played(),
        (R::Mana, _) => Msg::hud_inspector_refusal_mana(),
        (R::Cost, _) => Msg::hud_inspector_refusal_cost(),
        (R::Target, _) => Msg::hud_inspector_refusal_target(),
        (R::Tapped, _) => Msg::hud_inspector_refusal_tapped(),
        (R::SummoningSickness, _) => Msg::hud_inspector_refusal_summoning_sickness(),
        (R::CantAttack, _) => Msg::hud_inspector_refusal_cant_attack(),
        (R::DefenderNeeds { subtype }, _) => {
            Msg::hud_inspector_refusal_defender_needs(subtype.as_str())
        }
    }
}

/// Name the sector shown on the permanent's badge, including after a change of control.
fn sector_line(object: &ObjectView, words: &Words) -> Option<String> {
    object.designations.iter().find_map(|designation| {
        let DesignationView::Sector { sector } = designation else {
            return None;
        };
        let label = match sector {
            SectorView::Alpha => Msg::hud_control_sector_alpha(),
            SectorView::Beta => Msg::hud_control_sector_beta(),
            SectorView::Gamma => Msg::hud_control_sector_gamma(),
        };
        Some(words.format(&Msg::hud_inspector_sector(label)))
    })
}

/// Why some creatures can't block this attacker: a line for each different label it has.
fn pile_lines(object: &ObjectView, words: &Words) -> impl Iterator<Item = String> {
    let blocked_from = |side| {
        object
            .designations
            .contains(&DesignationView::BlockedFromPile { side })
    };
    [
        (
            blocked_from(PileSideView::Left),
            Msg::hud_inspector_blocked_from_left(),
        ),
        (
            blocked_from(PileSideView::Right),
            Msg::hud_inspector_blocked_from_right(),
        ),
    ]
    .into_iter()
    .filter_map(|(labelled, line)| labelled.then(|| words.format(&line)))
}

/// Public designations and values chosen for this object.
fn add_designations(input: &CardInputs<'_>, lines: &mut Vec<String>) {
    let object = input.object;
    let words = input.words;
    lines.extend(
        object
            .class_level()
            .map(|level| words.format(&Msg::hud_inspector_level(i64::from(level)))),
    );
    lines.extend(sector_line(object, words));
    lines.extend(pile_lines(object, words));
    lines.extend(input.common.iter().map(|msg| words.format(msg)));
    if let Some(mask) = object.changed_colors() {
        lines.push(words.format(&super::colors::current(mask)));
    }
    if let Some(value) = object.chosen.as_deref() {
        let label = if object.chosen_player {
            Msg::hud_inspector_chosen_player(value)
        } else {
            Msg::hud_inspector_chosen(value)
        };
        lines.push(words.format(&label));
    }
}

/// The lines under the face that say what the face cannot, in the web's order: the value it
/// chose, the card a copy really is, that it is phased out, its owner when another
/// player controls it, its power and toughness against the printed ones, its counters, its
/// damage and summoning sickness, and on the stack, its X and the costs it was cast with.
fn state(input: &CardInputs<'_>) -> Vec<String> {
    let object = input.object;
    let words = input.words;
    let mut lines: Vec<_> = input.damage.iter().map(|line| words.format(line)).collect();
    add_designations(input, &mut lines);
    lines.extend(object.copy_name.clone());
    lines.extend(object.type_line.clone());
    if let Some(rules) = input.changed_text {
        lines.extend(rules.lines().filter(|l| !l.is_empty()).map(str::to_owned));
    }
    // The abilities other objects granted, which no paragraph of the printed text says.
    lines.extend(object.granted.iter().cloned());
    lines.extend(
        (object.really.as_ref())
            .map(|really| words.format(&Msg::hud_inspector_copy(really.as_str()))),
    );
    if object.zone == ZoneName::Battlefield {
        // One reminder line for each of these keywords the permanent has, granted ones included.
        let reminders = [
            (Keyword::Shadow, Msg::hud_inspector_shadow()),
            (Keyword::Defender, Msg::hud_inspector_defender()),
            (Keyword::Fear, Msg::hud_inspector_fear()),
            (Keyword::Intimidate, Msg::hud_inspector_intimidate()),
            (Keyword::Skulk, Msg::hud_inspector_skulk()),
            (Keyword::Horsemanship, Msg::hud_inspector_horsemanship()),
            (Keyword::Flanking, Msg::hud_inspector_flanking()),
        ];
        for (keyword, msg) in &reminders {
            if object.keywords.contains(keyword) {
                lines.push(words.format(msg));
            }
        }
    }
    lines.extend((object.phased_out).then(|| words.format(&Msg::hud_inspector_phased_out())));
    super::permission::add_lines(object, words, &mut lines);
    if object.zone == ZoneName::Battlefield {
        if object.owner != object.controller {
            let owner = match object.owner {
                vellum_protocol::protocol::Side::YOU => Msg::hud_notices_you(),
                _ => Msg::hud_notices_opponent(),
            };
            lines.push(words.format(&Msg::hud_inspector_owner(owner)));
        }
        if let (Some(pt), Some([power, toughness])) = (&object.pt, input.printed)
            && (pt.power, pt.toughness) != (i64::from(power), i64::from(toughness))
        {
            lines.push(words.format(&Msg::hud_inspector_stats(
                i64::from(power),
                i64::from(toughness),
                pt.power,
                pt.toughness,
            )));
        } else if let (Some(pt), None) = (object.pt, input.printed) {
            lines.push(words.format(&Msg::hud_inspector_current_stats(pt.power, pt.toughness)));
        }
    }
    for counter in object.counters.iter().filter(|counter| counter.count != 0) {
        lines.push(counter.kind.count_label(counter.count));
    }
    if object.zone == ZoneName::Battlefield {
        if object.damage > 0 {
            lines.push(words.format(&Msg::hud_inspector_damage(object.damage)));
        }
        if object.summoning_sick {
            lines.push(words.format(&Msg::hud_inspector_summoning_sick()));
        }
    }
    if object.zone == ZoneName::Stack
        && let Some((x, paid)) = input.costs
    {
        if let Some(x) = x {
            lines.push(words.format(&Msg::hud_inspector_x(i64::try_from(x).unwrap_or(i64::MAX))));
        }
        let costs = paid
            .iter()
            .filter_map(paid_word)
            .map(|word| words.format(&word))
            .collect::<Vec<_>>()
            .join(", ");
        if !costs.is_empty() {
            lines.push(words.format(&Msg::hud_inspector_cast_with(costs)));
        }
        lines.extend(paid.iter().filter_map(|cost| match cost {
            PaidCost::Beheld { what } => {
                Some(words.format(&Msg::hud_inspector_beheld(what.as_str())))
            }
            _ => None,
        }));
    }
    lines
}

/// The name of an alternative or additional cost, as its keyword is written, or none for a
/// cost with a line of its own.
fn paid_word(cost: &PaidCost) -> Option<Msg> {
    Some(match cost {
        PaidCost::Kicker => Msg::hud_inspector_paid_kicker(),
        PaidCost::KickerWith { costs } => Msg::hud_inspector_paid_kicker_with(costs.as_str()),
        PaidCost::Offspring => Msg::hud_inspector_paid_offspring(),
        PaidCost::Awaken => Msg::hud_inspector_paid_awaken(),
        PaidCost::Impending => Msg::hud_inspector_paid_impending(),
        PaidCost::Overload => Msg::hud_inspector_paid_overload(),
        PaidCost::Evoke => Msg::hud_inspector_paid_evoke(),
        PaidCost::Flashback => Msg::hud_inspector_paid_flashback(),
        PaidCost::Escape => Msg::hud_inspector_paid_escape(),
        PaidCost::Replicate => Msg::hud_inspector_paid_replicate(),
        PaidCost::Spectacle => Msg::hud_inspector_paid_spectacle(),
        PaidCost::Surge => Msg::hud_inspector_paid_surge(),
        PaidCost::WebSlinging => Msg::hud_inspector_paid_web_slinging(),
        PaidCost::Sneak => Msg::hud_inspector_paid_sneak(),
        PaidCost::JumpStart => Msg::hud_inspector_paid_jump_start(),
        PaidCost::Mayhem => Msg::hud_inspector_paid_mayhem(),
        PaidCost::Freerunning => Msg::hud_inspector_paid_freerunning(),
        PaidCost::Prowl => Msg::hud_inspector_paid_prowl(),
        PaidCost::BeamMeUp => Msg::hud_inspector_paid_beam_me_up(),
        PaidCost::Cleave => Msg::hud_inspector_paid_cleave(),
        PaidCost::Squad => Msg::hud_inspector_paid_squad(),
        PaidCost::SquadWith { count } => {
            Msg::hud_inspector_paid_squad_with(i64::try_from(*count).unwrap_or(i64::MAX))
        }
        PaidCost::RepeatedWith { cost, count } => Msg::hud_inspector_paid_repeated_with(
            cost.clone(),
            i64::try_from(*count).unwrap_or(i64::MAX),
        ),
        PaidCost::Harmonize => Msg::hud_inspector_paid_harmonize(),
        PaidCost::Gift => Msg::hud_inspector_paid_gift(),
        PaidCost::Conspire => Msg::hud_inspector_paid_conspire(),
        PaidCost::Beheld { .. } => return None,
    })
}

/// An inspector slot described relative to its card.
pub use kit_base::data::profiles::InspectorPlace as Placed;

/// `inspectorPlace`, on a stage as tall as `data.stage_height` and as wide as `window`'s shape
/// makes it, turned into logical points of `window`.
#[must_use]
pub fn stage_place(
    area: Rect,
    (data, card): (Inspector, Card),
    card_pos: (f32, Vec2),
    taken: bool,
    targets: &[Rect],
    dual: bool,
) -> Placed {
    stage_place_with_extra(
        area,
        (data, card),
        card_pos,
        taken,
        (targets, &[]),
        dual,
        0.0,
    )
}

/// `stage_place`, accounting for `extra_height` (in logical points) below the card face.
#[must_use]
pub fn stage_place_with_extra(
    area: Rect,
    (data, card): (Inspector, Card),
    card_pos: (f32, Vec2),
    taken: bool,
    (targets, fixed): (&[Rect], &[Rect]),
    dual: bool,
    extra_height: f32,
) -> Placed {
    let boxes = |rects: &[Rect]| -> Vec<[f32; 4]> {
        rects
            .iter()
            .map(|target| [target.x, target.y, target.width, target.height])
            .collect()
    };
    data.place_with_extra(
        [area.x, area.y, area.width, area.height],
        card.height / card.width,
        card_pos,
        taken,
        (&boxes(targets), &boxes(fixed)),
        (dual, extra_height),
    )
}
