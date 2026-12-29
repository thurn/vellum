//! The badge of a player designation that carries rules of its own, such as the monarch
//! (CR 726): a plate in its holder's half of the table that names the designation when the
//! pointer, or a resting finger, is on it.
//!
//! Arena puts the monarch's badge at the left edge of the table, above the holder's avatar
//! (`5UHzpVvUkfI` 36:20, `gIhJjyoJ0_M` 38:20). When the monarch changes hands the badge
//! glides down or up the edge to the new holder's half in about 0.27 s, without fading
//! (`gIhJjyoJ0_M` 38:23.95 to 38:24.22). Vellum draws one badge for each designation, so the
//! layer keeps it as the same element while its holder changes and slides it from the slot
//! of the old holder's badge to the new holder's (`flat.json`'s `badge`).
//!
//! An emblem (CR 114) gets a plate of the same kind after its owner's designation badges, one
//! for each emblem name, showing the emblem's card, with a count when the player has more than
//! one of that name. Its tip shows the card at full size, which prints the emblem's text. Arena
//! puts a shield-shaped plate with the planeswalker's picture at the same place, the left edge
//! of its owner's half, as the ability that makes the emblem resolves (`0VsYGs88NXA` 57:07.0,
//! `3sEoP_s4DQE` 48:41.0). Emblems are read from the view at rest after the last script to end
//! (`HudIn::played`). While the prompt offers an activated ability of an emblem, its plate wears
//! the border of a card that can be used, and a press on it activates the ability (`activation`).
//!
//! The initiative (CR 725) gets a badge of the monarch's kind with a banner on it. A dungeon in
//! its owner's command zone (CR 309.2b) gets a plate after their emblems, showing the dungeon's
//! card and, beside it, the number of the room their venture marker is on in the gold plate a
//! Saga's current chapter wears. Its tip shows the room's name over the card at full size. No
//! recording shows either, so both are built from these pieces ("The initiative" and "A
//! dungeon" under "Not seen in Arena"). The plate fades out when a completed dungeon leaves.
//!
//! A player who can't gain life gets a badge of the monarch's kind with a life cross struck
//! through (`CantGainLife`), after the others, named "Your can't gain life" or "Opponent's
//! can't gain life". No recording shows one ("A player who can't gain life" under "Not seen in
//! Arena").
//!
//! Each commander that has dealt a player combat damage (CR 903.10a) gets a plate after their
//! other badges: the commander's card, as a small picture, and the total they have dealt. At 15
//! or more, a few points short of the 21 that lose the game, the plate's border and number take
//! the red of `color::STAT_DOWN`, which marks every loss on Vellum's table. Its tip reads
//! "Commander damage" over the commander's card ("Commander damage" under "Not seen in Arena";
//! Arena has no multiplayer game and so no commander damage). On the phone the opponents'
//! totals are already on their pager badges (`counts::players`), so this row is the viewer's.
//!
//! The city's blessing gets a badge of the monarch's kind with a city on it, after the
//! monarch's and the initiative's. Arena shows a shield-shaped plate with a picture of a golden
//! city at the same place, the left edge of its holder's half, which pops in with a flash as the
//! tenth permanent enters (`uzg_P976qhc` 55:27.5). Both players can hold it at once, and it
//! never changes hands, so each holder has a badge named as theirs that does not glide.
//!
//! An enduring story gets a badge of the same kind with an open book on it, after the city's
//! blessing's. It works as the blessing does: any number of players can have one (CR 702.195b)
//! and nobody loses it, so its badge does not glide either.
//!
//! Whether it is day or night (CR 732.1) belongs to the game, so one badge stands at the end of the
//! viewer's row with a sun or a moon over a line of trees on it. Arena puts a small picture of a
//! sunrise or a moonlit forest at the same place, the left edge of the viewer's half
//! (`woCWwYZ7hcs` 36:46 and 40:12). It changes just before the large sun or moon opens over
//! the table (`banner::day_night`).

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_base::pose::Curve;
use kit_base::tokens::{badge as badge_tokens, color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{
    Align, Anchor, Element, Justify, LayerDepth, Position, Presence, Shown, Timing, TipPlacement,
    TipSide, column, holder, text,
};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::{hover_tip, tip_label};
use vellum_messages::Msg;
use vellum_protocol::prompt::Purpose;
use vellum_protocol::protocol::{
    Candidate, DayNight, DecisionId, DungeonView, ObjectId, PlayerDesignation, PlayerState,
    PlayerView, Side, Status,
};

use super::HudIn;
use super::companion::Message;
use crate::art::day_night;
use game_table::table::PerSide;
use place::badge_area;

mod place;
mod speed;

pub use speed::{on_pager, speeds, spots, write_pulse};

/// The parent of the badge plates, including those that pass presses through to the table.
pub const NAME: &str = "designations";

/// The name of the Ring's emblem (CR 701.54a: "The Ring tempts you").
const RING: &str = "The Ring";

/// The commander damage from which a plate takes the warning tint (CR 903.10a loses the game
/// at 21).
const WARN_DAMAGE: u8 = 15;

/// The designations that have a badge. Protection from everything is drawn on the life orb
/// instead (`avatar_glow::protection`). The initiative's badge stands where the monarch's does,
/// after it when one player holds both, and the city's blessing's after those.
const SHOWN: [PlayerDesignation; 5] = [
    PlayerDesignation::Monarch,
    PlayerDesignation::Initiative,
    PlayerDesignation::CitysBlessing,
    PlayerDesignation::EnduringStory,
    PlayerDesignation::CantGainLife,
];

/// Whether `side` holds `designation` in `badges` (`HudIn::badges`). Both players can hold
/// the city's blessing at once (CR 702.131c: "Any number of players may have the city’s
/// blessing at the same time."), so each side is asked on its own.
fn holds(badges: PerSide<u8>, side: Side, designation: PlayerDesignation) -> bool {
    badges
        .get(side)
        .is_some_and(|bits| bits & (1 << designation as u8) != 0)
}

/// Whether only one player at a time can hold `designation`, so that its badge is one element
/// that glides to its new holder. The monarch and the initiative change hands; the city's
/// blessing and an enduring story never leave a player, and each holder has a badge of their own.
const fn exclusive(designation: PlayerDesignation) -> bool {
    !matches!(
        designation,
        PlayerDesignation::CitysBlessing
            | PlayerDesignation::EnduringStory
            | PlayerDesignation::CantGainLife
    )
}

/// Which badged designations the player of each of the first `sides` sides holds, one bit for each,
/// from the designations `held_by` gives each player as the table shows them: the client hands these to the HUD
/// (`HudIn::badges`), and builds the screen again when they change. A badge moves as the
/// script step that moves its designation begins, which is while the ability that moves it
/// resolves, as Arena moves the monarch's (`gIhJjyoJ0_M` 38:23.95). Before the table has shown
/// a view no player holds any, and there is no badge.
#[must_use]
pub fn held<'a>(
    sides: usize,
    held_by: impl Fn(Side) -> Option<&'a [PlayerDesignation]>,
) -> PerSide<u8> {
    PerSide::from_fn(sides, |side| {
        (held_by(side).unwrap_or_default().iter())
            .filter(|designation| SHOWN.contains(designation))
            .fold(0, |bits, &designation| bits | (1 << designation as u8))
    })
}

/// What each player's plates after their designation badges show in one view: how many
/// emblems they have, and the room their venture marker is on with the number of rooms in its
/// dungeon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Plates {
    emblems: usize,
    dungeon: Option<(u8, usize)>,
    /// The Ring's level and whether it is day or night, so that the plates are built again when
    /// one changes.
    ring: u8,
    day_night: Option<DayNight>,
    /// How many commanders have dealt the player damage and the total, so that the plates are
    /// built again when a commander deals more.
    hits: (usize, u32),
}

/// The [`Plates`] of the player of each of the first `sides` sides in `played`, the view at rest after the
/// last script to end, so that the client builds the screen again when an emblem is added or a
/// venture marker moves.
#[must_use]
pub fn plates_held(sides: usize, played: Option<&PlayerView>) -> PerSide<Plates> {
    PerSide::from_fn(sides, |side| {
        played.map_or(Plates::default(), |view| {
            let state = view.players.at(side);
            Plates {
                emblems: state.emblems.len(),
                dungeon: (state.dungeon.as_ref())
                    .map(|dungeon| (dungeon.room, dungeon.rooms.len())),
                ring: state.ring_level,
                day_night: view.day_night,
                hits: (
                    state.commander_damage.len(),
                    (state.commander_damage.iter())
                        .map(|damage| u32::from(damage.amount))
                        .sum(),
                ),
            }
        })
    })
}

/// Each name among `side`'s emblems in `view`, in the order they first got one, with how many
/// of that name they have.
fn emblems(view: &PlayerView, side: Side) -> Vec<(&str, usize)> {
    let mut named: Vec<(&str, usize)> = Vec::new();
    for name in &view.players.at(side).emblems {
        match named.iter_mut().find(|(other, _)| other == name) {
            Some((_, count)) => *count += 1,
            None => named.push((name, 1)),
        }
    }
    named
}

/// The emblems of `state`'s player named `name` that have an activated ability.
fn sources<'a>(state: &'a PlayerState, name: &'a str) -> impl Iterator<Item = ObjectId> + 'a {
    (state.activated_emblems.iter())
        .filter(move |emblem| {
            (state.emblems.get(usize::from(emblem.place))).is_some_and(|other| other == name)
        })
        .map(|emblem| emblem.slot)
}

/// The press that activates an ability of one of `side`'s emblems named `name`, if the prompt
/// offers one now: the first of them, since emblems of one name have the same abilities.
fn activation(input: &HudIn<'_>, side: Side, name: &str) -> Option<Message> {
    let view = input.view?;
    if input.viewing.is_some() || !input.prompt.is_some_and(|p| p.is(Purpose::Priority)) {
        return None;
    }
    let state = view.players.at(side);
    offered(view, |slot| {
        sources(state, name).any(|source| source == slot)
    })
}

/// The open decision of `view` that offers an ability of an emblem, if it does, so that the
/// client builds the plates again as that offer begins, moves to another decision or ends.
#[must_use]
pub fn activating(view: &PlayerView) -> Option<DecisionId> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let emblems = || (view.players.sides()).flat_map(|(_, state)| &state.activated_emblems);
    // Most games have no such emblem, and look no further.
    emblems().next()?;
    offered(view, |slot| emblems().any(|emblem| emblem.slot == slot)).map(|_| decision.id)
}

/// The press that takes the first candidate of the open decision that activates an ability of an
/// object `of` accepts, if there is one.
fn offered(view: &PlayerView, of: impl Fn(ObjectId) -> bool) -> Option<Message> {
    let Status::Deciding { decision } = &view.status else {
        return None;
    };
    let index = (decision.candidates.iter()).position(
        |candidate| matches!(candidate.option, Candidate::Activate { slot, .. } if of(slot)),
    )?;
    Some(Message::Take {
        decision: decision.id,
        index: u16::try_from(index).ok()?,
    })
}

/// The commanders that have dealt `side` combat damage in `view`, each with its name and the
/// total it has dealt (CR 903.10a). The name is `None` while the view does not carry the
/// commander's card, as the view of a commander in the command zone does not yet.
fn commander_hits(view: &PlayerView, side: Side) -> Vec<Hit<'_>> {
    (view.players.at(side).commander_damage.iter())
        .map(|damage| Hit {
            id: damage.from.0,
            name: (view.objects.iter())
                .find(|o| o.slot == damage.from)
                .and_then(|object| object.name.as_deref()),
            amount: damage.amount,
        })
        .collect()
}

/// One commander's damage to a player: the commander's slot, its name when known, and the total.
#[derive(Clone, Copy)]
struct Hit<'a> {
    id: u16,
    name: Option<&'a str>,
    amount: u8,
}

/// The cards the badges' tips show at full size: the designations', the emblems' and the
/// dungeons'.
pub fn faces(input: &HudIn<'_>) -> impl Iterator<Item = FaceId> {
    let (faces, badges) = (input.faces, input.badges);
    let designations = (SHOWN.into_iter())
        .filter(move |&designation| badges.sides().any(|side| holds(badges, side, designation)))
        .filter_map(move |designation| faces?.find(designation.title()));
    let emblems = (input.played.into_iter())
        .flat_map(move |view| badges.sides().map(|side| &view.players.at(side).emblems))
        .flatten()
        .filter_map(move |name| faces?.find(name));
    let dungeons = (input.played.into_iter())
        .flat_map(move |view| badges.sides().map(|side| &view.players.at(side).dungeon))
        .flatten()
        .filter_map(move |dungeon| faces?.find(&dungeon.name));
    let commanders = (input.played.into_iter())
        .flat_map(move |view| {
            badges
                .sides()
                .flat_map(move |side| commander_hits(view, side))
        })
        .filter_map(move |hit| faces?.find(hit.name?));
    designations
        .chain(emblems)
        .chain(dungeons)
        .chain(commanders)
}

/// The badges of the designations held as the table shows them, and of each player's emblems
/// and dungeon after them.
#[must_use]
pub fn furniture(input: &HudIn<'_>) -> Option<Element> {
    // On phones a held-up card browser (such as Scry) shades the table and uses the bottom-left
    // strip where stacked viewer badges (such as a dungeon's venture marker) sit.
    if input.profile.data().hud.floating_prompt.is_some()
        && !input.browser_hidden
        && input.prompt.is_some_and(crate::prompts::holds_up)
    {
        return None;
    }
    let mut badges: Vec<Element> = Vec::new();
    for side in input.sides() {
        let held = SHOWN
            .into_iter()
            .filter(|&designation| holds(input.badges, side, designation));
        let mut along = 0;
        for designation in held {
            badges.extend(badge(input, Shows::Designation(designation), side, along)?);
            along += 1;
        }
        let ring = input
            .played
            .map_or(0, |view| view.players.at(side).ring_level);
        for (name, count) in input.played.map_or_default(|view| emblems(view, side)) {
            let shows = if name == RING && ring > 0 {
                Shows::Ring(ring)
            } else {
                Shows::Emblem(name, count)
            };
            badges.extend(badge(input, shows, side, along)?);
            along += 1;
        }
        let dungeon = input
            .played
            .and_then(|view| view.players.at(side).dungeon.as_ref());
        if let Some(dungeon) = dungeon {
            badges.extend(badge(input, Shows::Dungeon(dungeon), side, along)?);
            along += 1;
        }
        if speed::in_row(input, side) {
            debug_assert_eq!(
                along,
                before_speed(input, side),
                "`speed::spots` finds the plate"
            );
            badges.extend(badge(input, Shows::Speed(input.speeds[side]), side, along)?);
            along += 1;
        }
        // On the phone the opponents' totals are on their pager badges (`counts::players`), and
        // a plate there would sit over the badge of another opponent.
        let pager = input.profile.data().hud.floating_prompt.is_some() && side != Side::YOU;
        for hit in (input.played)
            .filter(|_| !pager)
            .map_or_default(|view| commander_hits(view, side))
        {
            badges.extend(badge(input, Shows::Commander(hit), side, along)?);
            along += 1;
        }
        if side == Side::YOU
            && let Some(day_night) = input.played.and_then(|view| view.day_night)
        {
            // It is the game's, not a player's: it stands at the end of the viewer's row.
            badges.extend(badge(input, Shows::DayNight(day_night), side, along)?);
        }
    }
    badges.extend(speed::tiles(input));
    if badges.is_empty() {
        return None;
    }
    // Each badge is placed in the window by layout rather than anchored, so that the layer
    // slides it when its holder changes (`Style::layout_slide`).
    let window = input.window.size;
    // The pointer goes through a badge to the table, unless a press on it does something. What a
    // parent lets through its children let through too, so each badge says so for itself.
    for badge in &mut badges {
        badge.style.passes = badge.press.is_none();
    }
    let mut stage = holder()
        .name(NAME)
        .width(window.width)
        .height(window.height)
        .children(badges);
    stage.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
    Some(stage)
}

/// Registers the boxes of the viewer's badges with the placement scene while a phone's prompt is
/// up, so that the prompt's question is not written under them. They are drawn over its shade.
pub fn register(input: &HudIn<'_>) {
    let Some(scene) = input
        .placement_scene
        .filter(|_| input.prompt.is_some() && input.profile.data().hud.floating_prompt.is_some())
    else {
        return;
    };
    let side = Side::YOU;
    let after = input.played.map_or(0, |view| {
        commander_hits(view, side).len() + usize::from(view.day_night.is_some())
    });
    let count = before_speed(input, side) + usize::from(speed::in_row(input, side)) + after;
    for (area, _) in (0..count).filter_map(|along| badge_area(input, side, along)) {
        scene.register_badge(area);
    }
}

/// How many badges stand before the plate of `side`'s speed in their row.
fn before_speed(input: &HudIn<'_>, side: Side) -> usize {
    let held = SHOWN
        .into_iter()
        .filter(|&designation| holds(input.badges, side, designation));
    let played = input.played.map_or(0, |view| {
        emblems(view, side).len() + usize::from(view.players.at(side).dungeon.is_some())
    });
    held.count() + played
}

/// What a badge shows: a designation, the emblems of one name and how many there are, or a
/// dungeon and the room its owner's venture marker is on.
#[derive(Clone, Copy)]
enum Shows<'a> {
    Designation(PlayerDesignation),
    /// The Ring's emblem and how many times it has tempted its holder.
    Ring(u8),
    /// A player's speed, 1 to 4.
    Speed(u8),
    /// Whether it is day or night, which belongs to the game.
    DayNight(DayNight),
    Emblem(&'a str, usize),
    /// A commander and the combat damage it has dealt the badge's holder.
    Commander(Hit<'a>),
    Dungeon(&'a DungeonView),
}

/// `plate` with the mark that tells `shows` apart, `mark` tall, in a plate of `area`.
fn with_mark(
    input: &HudIn<'_>,
    mut plate: Element,
    (shows, side): (Shows<'_>, Side),
    face: Option<FaceId>,
    area: Rect,
    mark: f32,
) -> Element {
    match shows {
        Shows::Designation(PlayerDesignation::Initiative) => {
            plate.child(crate::art::initiative::banner(mark))
        }
        Shows::Designation(PlayerDesignation::CitysBlessing) => {
            plate.child(crate::art::blessing::city(mark))
        }
        Shows::Designation(PlayerDesignation::EnduringStory) => {
            plate.child(crate::art::story::book(mark))
        }
        Shows::Designation(PlayerDesignation::CantGainLife) => {
            plate.child(crate::art::no_life::struck_cross(mark))
        }
        Shows::Designation(_) => plate.child(crate::art::crown::crown(mark)),
        Shows::Emblem(_, count) => plate.children(emblem(input, face, area.height, count)),
        Shows::Ring(level) => plate
            .child(picture(input, face, area.height, &Msg::hud_badge_emblem()))
            .child(plaque(&level.to_string(), mark)),
        Shows::Commander(Hit { amount, .. }) => plate
            // Without the card's face only the number shows: the word would not fit the plate.
            .children(face.map(|_| picture(input, face, area.height, &Msg::hud_badge_commander())))
            .child(
                text(&amount.to_string())
                    .style(type_style::TIP)
                    .color(if amount >= WARN_DAMAGE {
                        color::STAT_DOWN
                    } else {
                        color::TEXT
                    })
                    .passes(true),
            ),
        Shows::Speed(speed) => speed::small(input, side, speed, plate),
        Shows::DayNight(time) => plate.child(day_night::picture(
            time,
            day_night::Size::on_plate(area.height - 2.0 * size::MENU_BORDER),
        )),
        Shows::Dungeon(dungeon) => {
            plate.style.leave = plate.style.enter;
            plate
                .child(picture(input, face, area.height, &Msg::hud_badge_dungeon()))
                .child(room_mark(dungeon.room, mark))
        }
    }
}

/// The name of the plate of `hit`, the damage a commander dealt `side`: the commander's name
/// (or its slot, while the view lacks the card) tells one player's plates apart, and the
/// seat tells the plates of different players apart.
fn commander_name(input: &HudIn<'_>, hit: Hit<'_>, title: &str, side: Side) -> String {
    let label = (input.words).lower(&input.words.format(&Msg::hud_badge_commander_damage()));
    let id = if hit.name.is_none() {
        format!(" {}", hit.id)
    } else {
        String::new()
    };
    match side.index() {
        0 => format!("Your {label} from {title}{id}"),
        1 => format!("Opponent's {label} from {title}{id}"),
        n => format!("Opponent {n}'s {label} from {title}{id}"),
    }
}

/// The badge of what `shows`, which `side` holds, and the tip that shows its card.
fn badge(input: &HudIn<'_>, shows: Shows<'_>, side: Side, along: usize) -> Option<[Element; 2]> {
    let (area, snaps) = badge_area(input, side, along)?;
    let tuning = input.data.flat.badge;
    let commander = &input.words.format(&Msg::hud_badge_commander());
    let time = &match shows {
        Shows::DayNight(DayNight::Day) => input.words.format(&Msg::hud_badge_day()),
        Shows::DayNight(DayNight::Night) => input.words.format(&Msg::hud_badge_night()),
        _ => String::new(),
    };
    let title = match shows {
        Shows::Designation(designation) => designation.title(),
        Shows::Emblem(title, _) => title,
        Shows::Commander(hit) => hit.name.unwrap_or(commander),
        Shows::Dungeon(dungeon) => &dungeon.name,
        Shows::Ring(_) => RING,
        Shows::Speed(_) => "Speed",
        Shows::DayNight(_) => time,
    };
    // A designation only one player can hold names its badge by its title alone, so that the
    // badge stays the same element when it changes hands. Anything else a player has is named
    // as theirs, so that both players' badges of the same kind are told apart.
    let glides = matches!(shows, Shows::Designation(d) if exclusive(d));
    let name = if glides || matches!(shows, Shows::DayNight(_)) {
        title.to_owned()
    } else {
        owned(input, shows, title, side)
    };
    let face = input.faces.and_then(|faces| faces.find(title));
    let plate = Element::new(Role::Region)
        .name(&name)
        .width(area.width)
        .height(area.height)
        .radius(size::TIP_RADIUS)
        .background(color::TIP)
        .border((color::METAL, size::MENU_BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .gap(space::S)
        .enter(Presence {
            opacity: Some(0.0),
            scale: Some(tuning.appear_scale),
            ..Presence::new(Timing::new(tuning.appear_ms, 0.0, Curve::EASE_OUT))
        })
        .position(Position::Absolute)
        .inset([Some(area.y), None, None, Some(area.x)])
        .passes(false);
    let mark = area.height * tuning.crown;
    let mut plate = with_mark(input, plate, (shows, side), face, area, mark);
    if matches!(shows, Shows::Commander(hit) if hit.amount >= WARN_DAMAGE) {
        plate.style.border = Some((color::STAT_DOWN, size::MENU_BORDER).into());
    }
    if let Shows::Emblem(title, _) = shows
        && input.played.is_some_and(|view| {
            let state = view.players.at(side);
            sources(state, title).next().is_some()
        })
    {
        // A button also while its ability can't be used, so that it stays the same element.
        plate.role = Role::Button;
        if let Some(message) = activation(input, side, title) {
            plate.style.border = Some((color::GOLD, size::MENU_BORDER).into());
            plate = plate.on_press(message);
        }
    }
    plate.layer_depth = LayerDepth::AboveCards;
    // Phone rows normally snap into place to clear the hand and prompt. A badge that
    // changes hands must still cross the table in either direction.
    if glides {
        slides(
            &mut plate,
            Timing::new(tuning.glide_ms, 0.0, Curve::EASE_IN_OUT),
        );
    } else if snaps {
        // Every element slides by default, so snapping takes a slide of no length.
        slides(&mut plate, Timing::new(0.0, 0.0, Curve::EASE_IN_OUT));
    }
    let room = match shows {
        Shows::Dungeon(dungeon) => dungeon.rooms.get(usize::from(dungeon.room)).cloned(),
        Shows::Commander(..) => Some(input.words.format(&Msg::hud_badge_commander_damage())),
        _ => None,
    };
    let preview = inspection(input, title, room.as_deref(), face);
    let tip = over(input, &name, preview, (side, plate.role));
    Some([plate, tip])
}

/// The name of what `shows`, titled `title`, as `side`'s: "Your speed", "Opponent's speed".
fn owned(input: &HudIn<'_>, shows: Shows<'_>, title: &str, side: Side) -> String {
    if let Shows::Commander(hit) = shows {
        return commander_name(input, hit, title, side);
    }
    // "Your can't gain life": the rule reads as a phrase, so it keeps no capital.
    let lowered = input.words.lower(title);
    let owned = if matches!(shows, Shows::Designation(PlayerDesignation::CantGainLife)) {
        lowered.as_str()
    } else {
        title.strip_prefix("The ").unwrap_or(title)
    };
    match side.index() {
        0 => format!("Your {owned}"),
        1 => format!("Opponent's {owned}"),
        n => format!("Opponent {n}'s {owned}"),
    }
}

/// The tip of `side`'s badge named `name`, which says `title`.
fn tip(input: &HudIn<'_>, name: &str, title: &str, side: Side) -> Element {
    over(
        input,
        name,
        inspection(input, title, None, None),
        (side, Role::Region),
    )
}

/// `preview` as the tip of `side`'s badge named `name`, an element of `role`.
fn over(input: &HudIn<'_>, name: &str, preview: Element, (side, role): (Side, Role)) -> Element {
    let tip = hover_tip(
        String::new(),
        name,
        input.data.flat.tooltip,
        TipPlacement {
            target: role,
            side: tip_side(side),
        },
    );
    let mut preview = preview.passes(true);
    preview.name = tip.name;
    preview.anchor = tip.anchor;
    preview
}

/// What an emblem's plate holds: the emblem's card, as tall as the plate less its border, or
/// the word "Emblem" (`hud-badge-emblem`) while the card has no face, and "x2" after it for two of the same name, as
/// a pile of lands counts its cards.
fn emblem(input: &HudIn<'_>, face: Option<FaceId>, height: f32, count: usize) -> Vec<Element> {
    let count = (count > 1).then(|| {
        text(&input.words.format(&Msg::hud_badge_count(
            i64::try_from(count).unwrap_or(i64::MAX),
        )))
        .style(type_style::TIP)
        .color(color::TEXT)
        .passes(true)
    });
    std::iter::once(picture(input, face, height, &Msg::hud_badge_emblem()))
        .chain(count)
        .collect()
}

/// The card `face` on a plate `height` points tall, as tall as the plate less its border, or
/// `fallback` while the card has no face.
fn picture(input: &HudIn<'_>, face: Option<FaceId>, height: f32, fallback: &Msg) -> Element {
    let card = input.profile.card();
    let tall = height - 2.0 * (size::MENU_BORDER + space::S);
    face.map_or_else(
        || {
            text(&input.words.format(fallback))
                .style(type_style::TIP)
                .color(color::TEXT)
                .passes(true)
        },
        |face| {
            let mut element = Element::new(Role::Region)
                .width(tall * card.width / card.height)
                .height(tall)
                .passes(true);
            element.shows = Some(Shown::Face(face, FaceSize::Board));
            element
        },
    )
}

/// The mark of the room at place `room` of a dungeon, `height` points tall: its number from
/// the top as a Roman numeral on the gold plate a Saga's current chapter wears
/// (`game_table::table::badges::saga`).
fn room_mark(room: u8, height: f32) -> Element {
    plaque(&roman(room.saturating_add(1)), height).name("venture marker")
}

/// `label` on a gold plate `height` points tall, as a Saga's chapter wears its number.
fn plaque(label: &str, height: f32) -> Element {
    let mut mark = Element::new(Role::Region)
        .height(height)
        .radius(height / 2.0)
        .background(color::GOLD)
        .border((badge_tokens::PLAQUE_BORDER, size::MENU_BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .passes(true)
        .child(
            text(label)
                .style(type_style::TIP)
                .color(badge_tokens::PLAQUE_INK)
                .passes(true),
        );
    mark.style.padding = [0.0, space::S, 0.0, space::S];
    mark
}

/// `number` in Roman numerals, as a Saga numbers its chapters.
fn roman(mut number: u8) -> String {
    let mut out = String::new();
    for (value, letters) in [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while number >= value {
            number -= value;
            out.push_str(letters);
        }
    }
    out
}

/// Gives `element` and everything in it the same slide, since the layer slides each node that
/// layout moves on its own.
fn slides(element: &mut Element, timing: Timing) {
    element.style.layout_slide = Some(timing);
    for child in &mut element.children {
        slides(child, timing);
    }
}

/// The designation's card, as Arena opens "The Monarch" over its badge, under its title, with
/// the name of the `room` a dungeon's venture marker is on between them, on its gold plate.
fn inspection(input: &HudIn<'_>, title: &str, room: Option<&str>, face: Option<FaceId>) -> Element {
    let available = input.profile.window().size.width - 2.0 * space::M;
    let width = available.min(size::VIEWER_MIN_WIDTH / 2.0);
    let card = input.profile.card();
    let face = face.map(|face| {
        let mut element = Element::new(Role::Region)
            .width(width)
            .height(width * card.height / card.width)
            .passes(true);
        element.shows = Some(Shown::Face(face, FaceSize::Full));
        element
    });
    let mut panel = tip_label(String::new());
    panel.role = Role::Region;
    panel.text = None;
    panel.style.direction = kit_ui::element::Direction::Column;
    panel.layer_depth = LayerDepth::Foreground;
    panel.child(
        column()
            .gap(space::S)
            .child(text(title).style(type_style::TIP).color(color::TEXT))
            .children(room.map(|room| {
                Element::new(Role::Region)
                    .padding(space::S)
                    .radius(size::TIP_RADIUS)
                    .background(color::GOLD)
                    .passes(true)
                    .child(
                        text(room)
                            .style(type_style::TIP)
                            .color(badge_tokens::PLAQUE_INK)
                            .passes(true),
                    )
            }))
            .children(face),
    )
}

/// Which way the tip of `side`'s badge opens: above the viewer's, toward the table, and below
/// each opponent's.
fn tip_side(side: Side) -> TipSide {
    if side == Side::YOU {
        TipSide::Above
    } else {
        TipSide::Below
    }
}
