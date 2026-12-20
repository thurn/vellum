//! The start feature's menu pages. These reuse the form's actions and fields
//! so that navigating between pages leaves edits in their owning feature.

mod about;
mod room;

use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{
    Action, Align, Element, Justify, Position, TextAlign, TipPlacement, TipSide, column, row, text,
};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::{FieldState, hover_tip, icon_button, icons};
use vellum_messages::Msg;

use super::super::menu::{MenuAction, Page};
use super::{Chosen, FormatPick, Inputs, Message, Screen, SettingsMessage, State};
use crate::screens::start::INVITE;

pub(super) fn view(page: Page, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let card = Card::fit(input.window, input.column.is_some());
    let link = |page: Page| {
        card.action(&words.format(&page.title()))
            .on_press(Message::Menu(MenuAction::Visit(page)))
    };
    let title = words.format(&page.title());
    if let Page::Format(_) = page {
        if state.dealing() {
            return card.progress(&title, &words.format(&Msg::screen_dealing()));
        }
        if let Some(session) = state.confirming.filter(|id| Some(*id) == input.session) {
            return card.question(
                &words.format(&Msg::screen_new_game()),
                &words.format(&Msg::screen_concede_confirm()),
                card.button(&words.format(&Msg::screen_return_to_game()))
                    .on_press(Message::Open(Screen::Game)),
                card.button(&words.format(&Msg::screen_concede_and_start()))
                    .on_press(Message::Start(Some(session))),
            );
        }
    }
    let mut footer = None;
    let body = match page {
        Page::Home => {
            let settings = card
                .action(&words.format(&Msg::screen_settings()))
                .on_press(SettingsMessage::Open);
            let home = if let Some(continuable) = input.saved_game {
                let resume = card
                    .action(&words.format(&Msg::screen_continue()))
                    .on_press(Message::Continue(continuable.clone()));
                card.home(
                    &title,
                    [
                        resume,
                        link(Page::SinglePlayer),
                        link(Page::Multiplayer),
                        settings,
                        link(Page::About),
                    ],
                )
            } else {
                card.home(
                    &title,
                    [
                        link(Page::SinglePlayer),
                        link(Page::Multiplayer),
                        settings,
                        link(Page::About),
                    ],
                )
            };
            return if input.column.is_some() || cfg!(any(target_os = "ios", target_os = "android"))
            {
                home
            } else {
                with_exit(home, input)
            };
        }
        Page::SinglePlayer => formats(card, link),
        Page::Format(_) => setup(card, state, input),
        Page::Draft => draft(card, input),
        Page::Multiplayer => multiplayer(card, state, input),
        Page::HostGame => host_formats(card, input),
        Page::Room => {
            let (body, actions) = room::view(card, state, input);
            footer = actions;
            body
        }
        Page::About => about::view(card, input),
        Page::Amethyst => crate::screens::amethyst::overview(card, state.amethyst(), input),
        Page::AmethystTopic(topic) => {
            crate::screens::amethyst::detail(card, topic, state.amethyst(), input)
        }
        Page::DeveloperTools | Page::Tool(_) => about::tools(card, input),
    };
    // A guest's close button leaves the room. The host's goes back and keeps the room open.
    let guest = (state.multiplayer.room.as_ref()).is_some_and(|room| room.you != 0);
    let close = if page == Page::Room && guest {
        Message::Room(super::super::RoomMessage::Leave)
    } else {
        Message::Menu(MenuAction::Back)
    };
    let close = icon_button(icons::CLOSE, &words.format(&Msg::screen_close()))
        .enabled(!state.dealing())
        .on_press(close);
    let header = if page == Page::About {
        // The developer tools and Amethyst design system gallery open from header icon buttons
        // beside the close button, all at the same size.
        let tools = icon_button(icons::WRENCH, &words.format(&Page::DeveloperTools.title()))
            .on_press(Message::Menu(MenuAction::Visit(Page::DeveloperTools)));
        let amethyst = icon_button(icons::AMETHYST, &words.format(&Page::Amethyst.title()))
            .on_press(Message::Menu(MenuAction::Visit(Page::Amethyst)));
        card.header_tools(&title, [tools, amethyst], close)
    } else {
        card.header(&title, close)
    };
    card.assemble(header, body, footer)
}

/// A sibling of the card stays outside the action column's focus group.
fn with_exit(home: Element, input: &Inputs) -> Element {
    let name = input.words.format(&Msg::screen_quit_game());
    let side = size::AMETHYST_EXIT;
    let safe = input.window.safe_area;
    let mut exit = amethyst::icon(icons::EXIT, &name);
    let mut glyph = row()
        .width(size::ICON)
        .height(size::ICON)
        .scale(ratio::AMETHYST_STAR_SCALE)
        .color(color::AMETHYST_TEXT)
        .passes(true);
    glyph.shows = exit.shows.take();
    let exit = exit
        .align_items(Align::Center)
        .justify_content(kit_ui::element::Justify::Center)
        .child(glyph)
        .width(side)
        .height(side)
        .radius(side / 2.0)
        .position(Position::Absolute)
        .inset([
            Some(safe.top + size::AMETHYST_EXIT_INSET),
            Some(safe.right + size::AMETHYST_EXIT_INSET),
            None,
            None,
        ])
        .on_press(Message::Menu(MenuAction::Quit));
    let tip = hover_tip(
        name.clone(),
        &name,
        input.tooltip,
        TipPlacement {
            target: Role::Button,
            side: TipSide::Below,
        },
    )
    .background(color::AMETHYST_PANEL)
    .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
    .color(color::AMETHYST_TEXT);
    home.child(exit).child(tip)
}

/// The format selector: one button for each format, Draft first, each opening its own page.
fn formats(card: Card, link: impl Fn(Page) -> Element) -> Element {
    let links = std::iter::once(Page::Draft).chain(FormatPick::ALL.map(Page::Format));
    card.body()
        .gap(space::M)
        .child(column().grow(1.0))
        .children(links.map(link))
        .child(column().grow(1.0))
}

/// The page Draft opens while Draft has no game: a sentence saying it is coming.
fn draft(card: Card, input: &Inputs) -> Element {
    card.body().justify_content(Justify::Center).child(
        text(&input.words.format(&Msg::screen_draft_coming()))
            .style(type_style::AMETHYST_CAPTION)
            .text_align(TextAlign::Center)
            .color(color::AMETHYST_TEXT)
            .shrink(0.0),
    )
}

/// The deck screen of the chosen format: its decks, the Commander opponent count, the AI's
/// effort and the fair deal, with Start at the foot of the card.
fn setup(card: Card, state: &State, input: &Inputs) -> Element {
    let chosen = Chosen::of(state, input);
    let words = input.words;
    let (start, back) = super::start_buttons(
        words,
        chosen.going_on,
        state,
        chosen.startable,
        input.session,
    );
    let action = |original: Element| {
        let mut button = card.action(&original.name).enabled(original.enabled);
        button.press = original.press;
        button
    };
    let label = words.format(&Msg::screen_ai_effort());
    let level = state.effort();
    let effort = card.volume(
        &label,
        level,
        &super::effort_label(level),
        Action::new(Message::Effort(level)),
    );
    let fair = card.preference_toggle(
        &words.format(&Msg::screen_fair_deal()),
        state.fair,
        None,
        Action::new(Message::FairDeal),
    );
    // Dandân's players share one deck, so there is no deck to choose.
    let decks = (state.format != FormatPick::Dandan)
        .then(|| [super::deck_pickers(words, state, card), preferences::rule()]);
    // Keep Start in the same scroll and focus order as the fields, so that even a
    // keyboard-sized window can reveal the active control in full. The space above Start
    // takes what the rows leave, which puts Start at the foot of the card.
    let body = card.body().gap(0.0);
    let width = card.width - 2.0 * (body.style.padding[1] + size::AMETHYST_HAIRLINE);
    body.children(decks.into_iter().flatten())
        .children(
            state
                .commander_game()
                .then(|| opponents(card, state, input, width)),
        )
        .child(effort)
        .child(preferences::rule())
        .child(fair)
        .child(row().grow(1.0).min_height(space::L))
        .children(back.map(|button| action(button).margin([0.0, 0.0, space::M, 0.0])))
        .child(action(start))
}

fn option(card: Card, name: &str, selected: bool) -> Element {
    let button = card
        .action(name)
        .style(type_style::AMETHYST_CAPTION)
        .height(size::AMETHYST_TARGET)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .padding(space::S)
        .selected(selected)
        .grow(1.0)
        .basis(0.0);
    if selected {
        button
            .background_image(vec![gradient::AMETHYST_CHECKED])
            .border((color::AMETHYST_HEADING, size::AMETHYST_HAIRLINE))
            .box_shadow(shadow::AMETHYST_LIT.to_vec())
    } else {
        button
    }
}

fn opponents(card: Card, state: &State, input: &Inputs, width: f32) -> Element {
    let label = input.words.format(&Msg::screen_opponents());
    count_row(
        card,
        &label,
        (super::OPPONENTS, state.opponents, Message::Opponents),
        width,
    )
}

/// A row of buttons, one for each count in `counts`, with `chosen` selected and each pressing
/// `press` with its count. They sit beside the `label` where the card is wide enough, and
/// under it, in one or two lines, where it is not.
fn count_row(
    card: Card,
    label: &str,
    (counts, chosen, press): (std::ops::RangeInclusive<u8>, u8, fn(u8) -> Message),
    width: f32,
) -> Element {
    let caption = text(label)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0);
    let buttons =
        |range: std::ops::RangeInclusive<u8>| {
            row().shrink(0.0).gap(space::S).children(range.map(|count| {
                option(card, &count.to_string(), chosen == count).on_press(press(count))
            }))
        };
    let (first, last) = counts.into_inner();
    let gaps = f32::from(last - first);
    let minimum = (gaps + 1.0) * size::AMETHYST_TARGET + gaps * space::S;
    // Reserve a full target for every count before giving the label its column.
    let line = if width >= minimum + size::SLIDER_WIDTH {
        row()
            .min_height(size::AMETHYST_ROW - size::AMETHYST_HAIRLINE)
            .align_items(Align::Center)
            .gap(space::M)
            .child(caption.grow(1.0).basis(0.0))
            .child(buttons(first..=last).width(minimum.max(width * ratio::AMETHYST_FIELD_SHARE)))
    } else {
        let group = column()
            .gap(space::S)
            .margin([space::S, 0.0, space::M, 0.0])
            .child(caption);
        if width >= minimum {
            group.child(buttons(first..=last))
        } else {
            let middle = first.midpoint(last);
            group
                .child(buttons(first..=middle))
                .child(buttons(middle + 1..=last))
        }
    };
    let mut group = column().shrink(0.0).child(line).child(preferences::rule());
    group.role = Role::Custom("setting");
    group
}

/// A text field of the Multiplayer page: what the layer's `Fields` hold under `name`, with
/// `placeholder` shown while it is empty.
fn field(input: &Inputs, name: &str, placeholder: String) -> Element {
    let state = FieldState {
        placeholder,
        ..input.fields.get(name)
    };
    amethyst::text_field(name, &state).margin([0.0, 0.0, space::S, 0.0])
}

/// A small heading over a group of controls.
fn caption(words: &str) -> Element {
    text(words)
        .style(type_style::AMETHYST_CAPTION)
        .color(color::AMETHYST_TEXT)
        .min_width(0.0)
        .margin([space::S, 0.0, 0.0, 0.0])
}

/// The Multiplayer page offers hosting, returning to a game, and joining an open game or
/// entering an invite.
fn multiplayer(card: Card, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let rejoin = state.multiplayer.rejoin.as_ref().map(|host| {
        card.action(&words.format(&Msg::screen_rejoin(host.as_str())))
            .on_press(Message::Rejoin)
    });
    let resume = state.multiplayer.resumable.then(|| {
        card.action(&words.format(&Msg::screen_resume()))
            .on_press(Message::ResumeHosted)
    });
    let host = card
        .action(&words.format(&Page::HostGame.title()))
        .on_press(Message::Menu(MenuAction::Visit(Page::HostGame)));
    let half = |button: Element| button.grow(1.0).basis(0.0).min_width(0.0);
    let join = half(card.action(&words.format(&Msg::screen_join())))
        .enabled(!state.multiplayer.invite.trim().is_empty())
        .on_press(Message::Join);
    let paste = half(card.action(&words.format(&Msg::screen_paste()))).on_press(Message::Paste);
    let invite = field(
        input,
        INVITE,
        words.format(&Msg::screen_invite_placeholder()),
    );
    card.body()
        .child(host)
        .children(rejoin)
        .children(resume)
        .child(preferences::rule())
        .children(open_games(card, state, input))
        .child(caption(&words.format(&Msg::screen_join_game())))
        .child(invite)
        .child(
            row()
                .shrink(0.0)
                .gap(space::M)
                .justify_content(Justify::Center)
                .child(paste)
                .child(join),
        )
}

fn open_games(card: Card, state: &State, input: &Inputs) -> Option<Element> {
    let lobbies = &state.multiplayer.lobbies;
    if lobbies.is_empty() {
        return None;
    }
    let words = input.words;
    let join = words.format(&Msg::screen_join());
    let rows = (1_i64..).zip(lobbies).map(|(number, lobby)| {
        let host = room::shown_name(words, &lobby.host);
        let format = room::format_title(words, &lobby.format);
        let mut description = words.format(&Msg::screen_lobby(host, format));
        if lobby.seats > 2 {
            description = words.format(&Msg::screen_lobby_seats(
                description,
                i64::from(lobby.open_seats),
            ));
        }
        let label = room::label(&description);
        let button = card
            .button(&join)
            .on_press(Message::JoinLobby(lobby.invite.clone()));
        let layout = if input.column.is_some() {
            column()
                .gap(space::S)
                .child(label)
                .child(button.align_self(Align::Stretch))
        } else {
            row()
                .align_items(Align::Center)
                .gap(space::M)
                .child(label.grow(1.0).basis(0.0))
                .child(button)
        };
        layout
            .name(&words.format(&Msg::screen_lobby_row(number)))
            .shrink(0.0)
    });
    Some(
        column()
            .shrink(0.0)
            .gap(space::S)
            .child(caption(&words.format(&Msg::screen_open_games())))
            .children(rows)
            .child(preferences::rule()),
    )
}

/// Host game's format picker, laid out as Single player's: one button for each format, each
/// opening a room of that format at once.
fn host_formats(card: Card, input: &Inputs) -> Element {
    let picks = FormatPick::ALL.map(|pick| {
        card.action(&input.words.format(&pick.title()))
            .on_press(Message::Host(pick))
    });
    card.body()
        .gap(space::M)
        .child(column().grow(1.0))
        .children(picks)
        .child(column().grow(1.0))
}
