//! The start feature's menu pages. These reuse the form's actions and fields
//! so that navigating between pages leaves edits in their owning feature.

mod about;
mod developer;
mod room;
mod supplement;

#[cfg(test)]
mod stories;

use game_table::words::Words;
use kit_base::tokens::{color, gradient, ratio, shadow, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{
    Action, Align, Element, Justify, Position, TextAlign, TipPlacement, TipSide, column, row, text,
};
use kit_ui::widgets::amethyst::{self, Card, preferences};
use kit_ui::widgets::{FieldState, hover_tip, icons};
use vellum_messages::Msg;
use vellum_protocol::{MatchLength, MatchOptions};

use super::super::ModeMenu;
use super::super::menu::{MenuAction, Page};
use super::super::multiplayer::Connecting;
use super::{Chosen, Inputs, Message, Screen, SettingsMessage, Setup, State};
use crate::screens::start::INVITE;

pub(super) fn view(page: Page, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let card = Card::fit(input.window, input.column.is_some());
    let link = |page: Page| {
        card.navigation(&words.format(&page.title()))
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
        Page::Home => return home(card, &title, input, link),
        Page::SinglePlayer | Page::MoreSinglePlayer | Page::HostGame | Page::MoreHostGame => {
            formats(card, words, input.menu, page, state.multiplayer.options)
        }
        Page::Format(_) => setup(card, state, input),
        Page::Draft => draft(card, input),
        Page::Multiplayer => multiplayer(card, state, input),
        Page::Room => {
            let (body, actions) = room::view(card, state, input);
            footer = actions;
            body
        }
        Page::Supplements => {
            let (body, actions) = supplement::view(card, state, input);
            footer = actions;
            body
        }
        Page::ConfirmUninstall(uninstall) => {
            return about::confirm_uninstall(card, input, uninstall);
        }
        Page::About => {
            footer = Some(about::footer(card, input));
            about::view(card, input)
        }
        Page::Amethyst => crate::screens::amethyst::overview(card, state.amethyst(), input),
        Page::AmethystTopic(topic) => {
            crate::screens::amethyst::detail(card, topic, state.amethyst(), input)
        }
        Page::DeveloperSettings => developer::view(card, state, input),
        Page::DeveloperTools | Page::Tool(_) => about::tools(card, input),
    };
    // A guest's close button leaves the room. The host's goes back and keeps the room open.
    let guest = (state.multiplayer.room.as_ref()).is_some_and(|room| room.you != 0);
    let close = if page == Page::Room && guest {
        Message::Room(super::super::RoomMessage::Leave)
    } else {
        Message::Menu(MenuAction::Back)
    };
    let close = Card::header_button(icons::CLOSE, &words.format(&Msg::screen_close()))
        .enabled(!state.dealing())
        .on_press(close);
    card.assemble(card.header(&title, close), body, footer)
}

fn home(card: Card, title: &str, input: &Inputs, link: impl Fn(Page) -> Element) -> Element {
    let settings = card
        .navigation(&input.words.format(&Msg::screen_settings()))
        .on_press(SettingsMessage::Open);
    let reserved = if input.update_notice {
        size::TARGET
    } else {
        0.0
    };
    let card_view = if let Some(continuable) = input.saved_game {
        let resume = card
            .navigation(&input.words.format(&Msg::screen_continue()))
            .on_press(Message::Continue(continuable.clone()));
        card.home(
            title,
            [
                resume,
                link(Page::SinglePlayer),
                link(Page::Multiplayer),
                settings,
                link(Page::About),
            ],
            reserved,
        )
    } else {
        card.home(
            title,
            [
                link(Page::SinglePlayer),
                link(Page::Multiplayer),
                settings,
                link(Page::About),
            ],
            reserved,
        )
    };
    if input.column.is_some() || cfg!(any(target_os = "ios", target_os = "android")) {
        card_view
    } else {
        with_exit(card_view, input)
    }
}

/// A sibling of the card stays outside the action column's focus group.
fn with_exit(home: Element, input: &Inputs) -> Element {
    let name = input.words.format(&Msg::screen_quit_game());
    let side = size::EXIT;
    let safe = input.window.safe_area;
    let mut exit = amethyst::icon(icons::EXIT, &name);
    let mut glyph = row()
        .width(size::ICON)
        .height(size::ICON)
        .scale(ratio::STAR_SCALE)
        .color(color::TEXT)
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
            Some(safe.top + size::EXIT_INSET),
            Some(safe.right + size::EXIT_INSET),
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
    .background(color::CARD_PANEL)
    .border((color::SILVER, size::HAIRLINE))
    .color(color::TEXT);
    home.child(exit).child(tip)
}

/// Both selectors use the same ordering. Only Single Player offers Draft.
fn formats(
    card: Card,
    words: &Words,
    menu: &ModeMenu,
    page: Page,
    options: MatchOptions,
) -> Element {
    let link = |page: Page| {
        card.navigation(&words.format(&page.title()))
            .on_press(Message::Menu(MenuAction::Visit(page)))
    };
    let (modes, more) = match page {
        Page::SinglePlayer => (&menu.primary, Some(Page::MoreSinglePlayer)),
        Page::HostGame => (&menu.primary, Some(Page::MoreHostGame)),
        _ => (&menu.more, None),
    };
    let buttons = modes.iter().copied().map(|pick| {
        if matches!(page, Page::SinglePlayer | Page::MoreSinglePlayer) {
            return link(Page::Format(pick));
        }
        let button = card
            .navigation(&words.format(&pick.title()))
            .on_press(Message::Host(pick, pick.options(options)));
        if pick.constructed() {
            match_setup(
                card,
                words,
                options,
                Message::HostMatchLength,
                Message::HostAnte,
            )
            .child(button)
        } else {
            button
        }
    });
    card.body()
        .gap(space::M)
        .children((page == Page::SinglePlayer).then(|| link(Page::Draft)))
        .children(buttons)
        .children(more.filter(|_| !menu.more.is_empty()).map(link))
}

/// The page Draft opens while Draft has no game: a sentence saying it is coming.
fn draft(card: Card, input: &Inputs) -> Element {
    card.body().justify_content(Justify::Center).child(
        text(&input.words.format(&Msg::screen_draft_coming()))
            .style(type_style::CAPTION)
            .text_align(TextAlign::Center)
            .color(color::TEXT)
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
    let body = card.body().gap(0.0);
    let width = card.width - 2.0 * (body.style.padding[1] + size::HAIRLINE);
    let fair_label = words.format(&Msg::screen_fair_deal());
    let summary = words.format(&Msg::screen_fair_deal_info());
    let fair = card.preference_toggle(
        &fair_label,
        state.fair,
        Some(preferences::Help {
            action: Action::new(Message::FairDealInfo),
            words: summary.clone(),
            open: state.fair_info,
            more: None,
        }),
        Action::new(Message::FairDeal),
    );
    let fair_tip = (!state.fair_info && state.open_dropdown().is_none()).then(|| {
        hover_tip(
            summary,
            &preferences::info_name(&fair_label),
            input.tooltip,
            TipPlacement {
                target: Role::Button,
                side: TipSide::Below,
            },
        )
        .width(width)
        .background(color::CARD_PANEL)
        .border((color::SILVER, size::HAIRLINE))
    });
    // Players who share one library have no deck to choose.
    let decks = (state.format.setup != Setup::Shared)
        .then(|| [super::deck_pickers(words, state, card), preferences::rule()]);
    // Keep Start in the same scroll and focus order as the fields, so that even a
    // keyboard-sized window can reveal the active control in full. The space above Start
    // takes what the rows leave, which puts Start at the foot of the card.
    let supplements =
        supplement::opener(card, state, input, false).map(|row| [row, preferences::rule()]);
    body.children(decks.into_iter().flatten())
        .children(supplements.into_iter().flatten())
        .children(state.format.constructed().then(|| {
            match_setup(
                card,
                words,
                state.match_options,
                Message::MatchLength,
                Message::Ante,
            )
            .child(preferences::rule())
        }))
        .children((state.format.setup == Setup::Pod).then(|| opponents(card, state, input, width)))
        .child(effort)
        .child(preferences::rule())
        .child(fair)
        .children(fair_tip)
        .child(row().grow(1.0).min_height(space::L))
        .children(back.map(|button| action(button).margin([0.0, 0.0, space::M, 0.0])))
        .child(action(start))
}

fn match_setup(
    card: Card,
    words: &Words,
    options: MatchOptions,
    choose: fn(MatchLength) -> Message,
    ante: Message,
) -> Element {
    let choices = [MatchLength::One, MatchLength::BestOfThree].map(|length| {
        option(
            card,
            &words.format(&match_label(length)),
            options.match_length == length,
        )
        .on_press(choose(length))
    });
    column()
        .shrink(0.0)
        .child(row().gap(space::S).children(choices))
        .child(card.preference_toggle(
            &words.format(&Msg::screen_ante()),
            options.ante,
            None,
            Action::new(ante),
        ))
        .child(
            room::label(&words.format(&Msg::screen_ante_description())).margin([
                0.0,
                0.0,
                space::S,
                0.0,
            ]),
        )
}

fn match_label(length: MatchLength) -> Msg {
    match length {
        MatchLength::One => Msg::screen_best_of_one(),
        MatchLength::BestOfThree => Msg::screen_best_of_three(),
    }
}

fn option(card: Card, name: &str, selected: bool) -> Element {
    let button = card
        .action(name)
        .style(type_style::CAPTION)
        .height(size::TARGET)
        .radius(size::FIELD_RADIUS)
        .padding(space::S)
        .selected(selected)
        .grow(1.0)
        .basis(0.0);
    if selected {
        button
            .background_image(vec![gradient::CHECKED])
            .border((color::HEADING, size::HAIRLINE))
            .box_shadow(shadow::LIT.to_vec())
    } else {
        button
    }
}

fn opponents(card: Card, state: &State, input: &Inputs, width: f32) -> Element {
    let label = input.words.format(&Msg::screen_opponents());
    count_row(
        card,
        &label,
        (
            state.format.min_seats - 1..=state.format.max_seats - 1,
            state.opponents_in(state.format),
            Message::Opponents,
        ),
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
        .style(type_style::CAPTION)
        .color(color::TEXT)
        .min_width(0.0);
    let buttons =
        |range: std::ops::RangeInclusive<u8>| {
            row().shrink(0.0).gap(space::S).children(range.map(|count| {
                option(card, &count.to_string(), chosen == count).on_press(press(count))
            }))
        };
    let (first, last) = counts.into_inner();
    let gaps = f32::from(last - first);
    let minimum = (gaps + 1.0) * size::TARGET + gaps * space::S;
    // Reserve a full target for every count before giving the label its column.
    let line = if width >= minimum + size::SLIDER_WIDTH {
        row()
            .min_height(size::ROW - size::HAIRLINE)
            .align_items(Align::Center)
            .gap(space::M)
            .child(caption.grow(1.0).basis(0.0))
            .child(buttons(first..=last).width(minimum.max(width * ratio::FIELD_SHARE)))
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

fn invite_entry(card: Card, state: &State, input: &Inputs, gap: f32) -> Element {
    let words = input.words;
    let heading = row()
        .align_items(Align::Center)
        .gap(space::L)
        .shrink(0.0)
        .child(preferences::rule().grow(1.0))
        .child(
            text(&words.format(&Msg::screen_join_label()))
                .style(type_style::LABEL)
                .text_align(TextAlign::Center)
                .color(color::HEADING)
                .min_width(0.0),
        )
        .child(preferences::rule().grow(1.0));
    let hint = if card.stacked() {
        Msg::screen_invite_short()
    } else {
        Msg::screen_invite_placeholder()
    };
    let invite = FieldState {
        placeholder: words.format(&hint),
        ..input.fields.get(INVITE)
    };
    // Reserve the mark's space inside the field so a tap on it still focuses the input.
    let mut field = amethyst::text_field(INVITE, &invite).min_height(size::ICON_BUTTON);
    field.style.padding[3] = space::M + size::CHECK + space::M;
    let link = amethyst::form::mark(icons::LINK, size::CHECK)
        .position(Position::Absolute)
        .inset([None, None, None, Some(space::M)])
        .color(color::SILVER);
    let connecting = state.multiplayer.connecting.as_ref();
    let here = connecting == Some(&Connecting::Invite);
    let submit = card
        .action(&join_label(words, Msg::screen_join_game(), here))
        .min_height(size::ICON_BUTTON)
        .enabled(connecting.is_none() && !state.multiplayer.invite.trim().is_empty())
        .on_press(Message::Join);
    column()
        .name("invite entry")
        .shrink(0.0)
        .gap(gap)
        .child(heading)
        .child(
            column()
                .shrink(0.0)
                .justify_content(Justify::Center)
                .child(field)
                .child(link),
        )
        .child(submit)
        .children(here.then(|| cancel_join(card, words)))
}

/// The label of a control that joins a game: `Connecting…` while its join is in progress.
fn join_label(words: &Words, idle: Msg, connecting: bool) -> String {
    words.format(&if connecting {
        Msg::screen_connecting()
    } else {
        idle
    })
}

/// The button under or beside a connecting control that stops its join.
fn cancel_join(card: Card, words: &Words) -> Element {
    card.action(&words.format(&Msg::prompt_cancel()))
        .min_height(size::ICON_BUTTON)
        .on_press(Message::CancelJoin)
}

/// The Multiplayer page offers hosting, returning to a game, and joining an open game or
/// entering an invite.
fn multiplayer(card: Card, state: &State, input: &Inputs) -> Element {
    let words = input.words;
    let connecting = state.multiplayer.connecting.as_ref();
    let idle = connecting.is_none();
    let rejoining = connecting == Some(&Connecting::Rejoin);
    let rejoin = state.multiplayer.rejoin.as_ref().map(|host| {
        let idle_label = Msg::screen_rejoin(host.as_str());
        card.action(&join_label(words, idle_label, rejoining))
            .min_height(size::ICON_BUTTON)
            .enabled(idle)
            .on_press(Message::Rejoin)
    });
    let resume = state.multiplayer.resumable.then(|| {
        card.action(&words.format(&Msg::screen_resume()))
            .min_height(size::ICON_BUTTON)
            .enabled(idle)
            .on_press(Message::ResumeHosted)
    });
    let host = card
        .primary_button(&words.format(&Page::HostGame.title()))
        .align_self(Align::Stretch)
        .shrink(0.0)
        .style(type_style::ACTION)
        .min_height(size::ICON_BUTTON)
        .enabled(idle)
        .on_press(Message::Menu(MenuAction::Visit(Page::HostGame)));
    // A keyboard can leave less than half a card. Tighten the gaps so Join game
    // stays inside the scroll viewport while the player edits the invite.
    let gap = if input.column.is_none() && card.height < size::REFERENCE / 2.0 {
        space::S
    } else {
        space::L
    };
    card.body()
        .gap(gap)
        .child(host)
        .child(invite_entry(card, state, input, gap))
        .children(rejoin)
        .children(rejoining.then(|| cancel_join(card, words)))
        .children(resume)
        .children(open_games(card, state, input))
}

fn open_games(card: Card, state: &State, input: &Inputs) -> Option<Element> {
    let mut lobbies = state
        .multiplayer
        .lobbies
        .iter()
        .filter_map(|lobby| Some((lobby, input.menu.find(&lobby.format)?)))
        .peekable();
    lobbies.peek()?;
    let words = input.words;
    let join = words.format(&Msg::screen_join());
    let connecting_label = words.format(&Msg::screen_connecting());
    let rows = (1_i64..).zip(lobbies).map(|(number, (lobby, mode))| {
        let host = room::shown_name(words, &lobby.host);
        let format = words.format(&mode.title());
        let mut description = words.format(&Msg::screen_lobby(host, format));
        if lobby.seats > 2 {
            description = words.format(&Msg::screen_lobby_seats(
                description,
                i64::from(lobby.open_seats),
            ));
        }
        let label = room::label(&description);
        let connecting = state.multiplayer.connecting.as_ref();
        let here = matches!(connecting, Some(Connecting::Lobby(invite)) if *invite == lobby.invite);
        let button = card
            .button(if here { &connecting_label } else { &join })
            .enabled(connecting.is_none())
            .on_press(Message::JoinLobby(lobby.invite.clone()));
        let cancel = here.then(|| cancel_join(card, words));
        let layout = if input.column.is_some() {
            column()
                .gap(space::S)
                .child(label)
                .child(button.align_self(Align::Stretch))
                .children(cancel)
        } else {
            let line = row()
                .align_items(Align::Center)
                .gap(space::M)
                .child(label.grow(1.0).basis(0.0))
                .child(button);
            match cancel {
                Some(cancel) => column().gap(space::S).child(line).child(cancel),
                None => line,
            }
        };
        layout
            .name(&words.format(&Msg::screen_lobby_row(number)))
            .shrink(0.0)
    });
    Some(
        column()
            .shrink(0.0)
            .gap(space::S)
            .child(room::label(&words.format(&Msg::screen_open_games())))
            .children(rows),
    )
}
