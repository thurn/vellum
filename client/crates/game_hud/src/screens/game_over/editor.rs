//! The two piles between games. Arena pA-b71DMGcs at 09:28 and 10:26.5.
use std::collections::BTreeMap;

use game_table::faces::FaceList;
use game_table::words::Words;
use glam::Vec2;
use kit_base::pose::Curve;
use kit_base::tokens::{color, ratio, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{
    Align, Anchor, Element, Justify, Overflow, Position, Presence, Shown, TextAlign, Timing,
    column, holder, row, text,
};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::{button, primary, screen::backdrop};
use vellum_messages::Msg;
use vellum_protocol::match_play::{
    CardCounts, MatchChange, MatchPhase, MatchView, SideboardConstraints,
};
use vellum_protocol::protocol::{Side, TransferView};
use vellum_protocol::sideboard::{MATCH_BASICS, card_of_entry};

use super::{Inputs, Message, Pile, SideboardDraft, view};
use crate::hud::waiting::Room;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Editor {
    scores: [String; 2],
    clock: Option<String>,
    changes: Vec<TransferView>,
    limits: SideboardConstraints,
    cards: BTreeMap<String, (Option<u32>, Option<FaceId>)>,
}

impl Editor {
    pub(super) fn new(m: &MatchView, faces: &FaceList, words: &Words, room: &Room) -> Option<Self> {
        if m.phase != MatchPhase::Sideboarding {
            return None;
        }
        let opening = m.sideboard.as_ref()?;
        let score = |side, fallback, wins: u8| {
            let name = room
                .player_name(side)
                .map_or_else(|| words.format(&fallback), str::to_owned);
            format!("{name}  {wins}")
        };
        let cards = opening
            .opening
            .main
            .iter()
            .chain(&opening.opening.sideboard)
            .map(|(_, name)| name.as_str())
            .chain(MATCH_BASICS)
            .map(|entry| {
                let name = card_of_entry(entry);
                (entry.to_owned(), (faces.mana_value(name), faces.find(name)))
            })
            .collect();
        let changes = m
            .changes
            .iter()
            .filter_map(|change| match change {
                MatchChange::OwnershipTransfer { name, from, to } => Some(TransferView {
                    name: name.clone(),
                    from: *from,
                    to: *to,
                }),
                MatchChange::BasicLandsAdded { .. } => None,
            })
            .collect();
        Some(Self {
            scores: [
                score(Side::YOU, Msg::hud_notices_you(), m.wins.you),
                score(Side::OPPONENT, Msg::hud_notices_opponent(), m.wins.opponent),
            ],
            clock: m.remaining_ms.map(|ms| {
                let seconds = ms.div_ceil(1000);
                format!("{}:{:02}", seconds / 60, seconds % 60)
            }),
            changes,
            limits: opening.constraints,
            cards,
        })
    }

    pub(super) fn screen(&self, input: &Inputs, state: &super::State) -> Element {
        let words = &input.words.0;
        let area = input.window.safe_rect();
        let settlement = if self.changes.is_empty() {
            &input.settlement
        } else {
            &self.changes
        };
        let mut details = view::changed_cards(words, settlement);
        details.insert(0, words.format(&view::result_title(input.outcome.as_ref())));
        // The desktop menu and bug report stay above the result in the top right.
        let tools = if input.column.is_none() {
            size::ICON_BUTTON + 2.0 * space::M
        } else {
            0.0
        };
        // Text rows set a least height, not a fixed one: they grow with the font scale, and the
        // piles, which scroll, give up the space.
        let header = row()
            .margin([0.0, tools, 0.0, 0.0])
            .min_height(size::BUTTON_HEIGHT)
            .shrink(0.0)
            .align_items(Align::Center)
            .gap(space::S)
            .child(
                column().min_width(0.0).grow(1.0).basis(0.0).children(
                    self.scores
                        .iter()
                        .map(|s| label(s).min_height(size::BUTTON_HEIGHT / 2.0)),
                ),
            )
            .children(self.clock.as_ref().map(|s| label(s).shrink(0.0)))
            .child(
                control(button(
                    &words.format(&Msg::hud_game_over_view_battlefield()),
                ))
                .width((area.width * ratio::SIDEBOARD_VIEW_WIDTH).min(size::BUTTON_WIDTH))
                .on_press(Message::Shown(false)),
            );
        let mut body = column()
            .name("sideboard editor")
            .width(area.width)
            .height(area.height)
            .background(color::PANEL)
            .padding(space::S)
            .align_items(Align::Stretch)
            .child(header)
            .child(
                label(&details.join("   ·   "))
                    .color(color::GOLD)
                    .min_height(size::BUTTON_HEIGHT / 2.0)
                    .shrink(0.0),
            );
        if let Some(draft) = state.sideboard().filter(|d| !d.waiting()) {
            let target = state
                .preview
                .as_ref()
                .and_then(|p| p.drag.map(|(_, to)| to));
            body = self.edit(body, input, draft, target);
        } else {
            body = body.justify_content(Justify::Start).child(
                column().grow(1.0).justify_content(Justify::Center).child(
                    text(&words.format(&Msg::hud_game_over_wait()))
                        .style(type_style::TITLE)
                        .color(color::TEXT)
                        .text_align(TextAlign::Center),
                ),
            );
        }
        body.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
        let mut screen = holder()
            .name("game over screen")
            .modal()
            .child(backdrop(input.window.size).passes(false))
            .child(body);
        if let Some(preview) = &state.preview {
            let aspect = input.card.width / input.card.height;
            let (at, width, title) = match preview.drag {
                Some((at, _)) => (at, card_width(input), "carried copy"),
                None => (
                    area.centre(),
                    area.width.min(area.height * aspect) - space::L,
                    "inspected copy",
                ),
            };
            let mut card = match self.cards.get(&preview.name).and_then(|(_, face)| *face) {
                Some(face) => view::culprit_card(title, face, (width, 0.0), input.card),
                None => label(&preview.name)
                    .name(title)
                    .width(width)
                    .height(width / aspect)
                    .background(color::SURFACE)
                    .passes(true),
            };
            card.anchor = Some(Anchor::Point(at, Vec2::splat(0.5)));
            screen = screen.child(card);
        }
        screen.anchor = Some(Anchor::Point(Vec2::ZERO, Vec2::ZERO));
        screen
    }

    fn edit(
        &self,
        mut body: Element,
        input: &Inputs,
        draft: &SideboardDraft,
        target: Option<Pile>,
    ) -> Element {
        let words = &input.words.0;
        let area = input.window.safe_rect();
        let preview = draft.preview();
        let main = preview.main_count;
        let side = preview.sideboard_count;
        let side_title =
            Msg::hud_game_over_side(i64::from(side), i64::from(self.limits.max_sideboard));
        let main_title = Msg::hud_game_over_main(i64::from(main), i64::from(self.limits.min_main));
        let mut divider = row()
            .min_height(size::BUTTON_HEIGHT / 2.0)
            .shrink(0.0)
            .child(count(
                &words.format(&main_title),
                main < self.limits.min_main,
            ));
        let short = draft.basic_deficit();
        if short > 0 {
            let chosen = preview
                .basic_additions
                .iter()
                .map(|(n, _)| u16::from(*n))
                .sum::<u16>();
            let title = Msg::hud_game_over_basics(i64::from(chosen), i64::from(short));
            divider = divider.child(count(&words.format(&title), chosen < short));
        }
        let mut footer = row()
            .min_height(size::BUTTON_HEIGHT)
            .shrink(0.0)
            .align_items(Align::Center)
            .justify_content(Justify::End);
        if let Some(error) = draft.error() {
            footer = footer.child(
                text(&words.format(&error.message()))
                    .style(type_style::CAPTION)
                    .color(color::STAT_DOWN)
                    .min_width(0.0)
                    .grow(1.0)
                    .line_clamp(2),
            );
        }
        let done = control(primary(&words.format(&Msg::prompt_done())))
            .width((area.width * ratio::SIDEBOARD_DONE_WIDTH).min(size::BUTTON_WIDTH))
            .enabled(draft.can_submit())
            .on_press(Message::Done);
        body = body
            .child(
                count(&words.format(&side_title), side > self.limits.max_sideboard)
                    .grow(0.0)
                    .min_height(size::BUTTON_HEIGHT / 2.0)
                    .shrink(0.0),
            )
            .child(self.pile(input, Pile::Sideboard, &preview.split.sideboard, target))
            .child(divider);
        if short > 0 {
            body = body.child(lands(draft, area.width, words));
        }
        body = body
            .child(self.pile(input, Pile::Main, &preview.split.main, target))
            .child(footer.child(done));
        body
    }

    fn pile(
        &self,
        input: &Inputs,
        from: Pile,
        cards: &CardCounts,
        target: Option<Pile>,
    ) -> Element {
        let width = card_width(input);
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for (copies, name) in cards {
            let (mana, face) = self.cards.get(name).copied().unwrap_or_default();
            let mut card = Element::new(Role::Button)
                .name(name)
                .width(width)
                .height(width * input.card.height / input.card.width)
                .shrink(0.0)
                // Keep a moved card immediately visible and pressable instead of
                // inheriting the screen's fade-in from opacity 0.
                .enter(Presence::new(Timing::new(0.0, 0.0, Curve::EASE_OUT)))
                .on_press(Message::MoveCopy {
                    name: name.clone(),
                    from,
                });
            if let Some(id) = face {
                card.shows = Some(Shown::Face(id, FaceSize::Full));
            } else {
                card = card.child(label(name).passes(true));
            }
            let badge = label(
                &input
                    .words
                    .0
                    .format(&Msg::hud_badge_count(i64::from(*copies))),
            )
            .background(color::SURFACE)
            .position(Position::Absolute)
            .inset([Some(space::M), Some(0.0), None, None])
            .passes(true);
            groups.entry(mana).or_default().push(card.child(badge));
        }
        row()
            .name(from.region())
            .background(if target == Some(from) {
                color::SURFACE
            } else {
                color::SURFACE_SUNK
            })
            .grow(1.0)
            .basis(0.0)
            .min_height(0.0)
            .overflow(Overflow::Scroll)
            .gap(space::S)
            .align_items(Align::Start)
            .children(
                groups
                    .into_values()
                    .map(|cards| column().gap(space::S).shrink(0.0).children(cards)),
            )
    }
}

fn card_width(input: &Inputs) -> f32 {
    let area = input.window.safe_rect();
    (area.width * ratio::SIDEBOARD_CARD_WIDTH)
        .min(area.height * ratio::SIDEBOARD_CARD_HEIGHT_LIMIT)
        .clamp(size::TARGET, input.layout.card)
}

fn label(s: &str) -> Element {
    text(s)
        .style(type_style::CAPTION)
        .color(color::TEXT)
        .fit(true)
        .min_width(0.0)
}

fn count(s: &str, invalid: bool) -> Element {
    label(s)
        .color(if invalid {
            color::STAT_DOWN
        } else {
            color::TEXT
        })
        .grow(1.0)
}

fn control(element: Element) -> Element {
    element
        .min_width(size::TARGET)
        .height(size::TARGET)
        .padding(space::S)
        .shrink(0.0)
}

fn lands(draft: &SideboardDraft, width: f32, words: &Words) -> Element {
    let pair_width = 2.0 * size::TARGET + space::M;
    let inline = width
        >= MATCH_BASICS
            .iter()
            .fold(space::S, |total, _| total + pair_width + space::S);
    let additions = &draft.preview().basic_additions;
    let full = additions.iter().map(|(n, _)| u16::from(*n)).sum::<u16>() >= draft.basic_deficit();
    row()
        .gap(space::S)
        .shrink(0.0)
        .children(MATCH_BASICS.into_iter().map(|name| {
            let copies = additions
                .iter()
                .find(|(_, card)| card == name)
                .map_or(0, |(n, _)| *n);
            let choose = |add| Message::ChooseBasic {
                name: name.to_owned(),
                add,
            };
            let add = control(button(name)).enabled(!full).on_press(choose(true));
            let remove = control(button(
                &words.format(&Msg::hud_game_over_fewer(i64::from(copies))),
            ))
            .name(&words.format(&Msg::hud_game_over_remove(name)))
            .enabled(copies > 0)
            .on_press(choose(false));
            let pair = if inline {
                row()
                    .child(add.grow(1.0).basis(0.0))
                    .child(remove.width(size::TARGET))
            } else {
                column().child(add).child(remove)
            };
            pair.basis(0.0).grow(1.0).min_width(size::TARGET)
        }))
}
