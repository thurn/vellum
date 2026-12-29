//! Small menu stories. A recording cannot supply a mode absent from the installed app.
use super::*;
use crate::screens::start::FormatPick;
use crate::screens::start::deck::stories::{OUTSIDE, menu};
use kit_base::geometry::Window;

fn choices(element: &Element, result: &mut Vec<Message>) {
    if let Some(message @ (Message::Menu(_) | Message::Host(..))) = element
        .press
        .as_ref()
        .and_then(Action::downcast_ref::<Message>)
    {
        result.push(message.clone());
    }
    for child in &element.children {
        choices(child, result);
    }
}

fn visit(page: Page) -> Message {
    Message::Menu(MenuAction::Visit(page))
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Story {
    installed: Vec<String>,
    decks_for: Vec<String>,
}

#[test]
fn module_menu_story_references_require_known_descriptors() {
    assert_eq!(
        menu(&["missing".into()], &[]).unwrap_err(),
        "unknown story descriptor missing"
    );
    assert_eq!(
        menu(&[], &["outside".into()]).unwrap_err(),
        "deck without installed descriptor outside"
    );
}

#[test]
fn module_menu_stories_show_only_eligible_choices() {
    let words = game_table::words::english();
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: true,
    };
    let core = [
        FormatPick::DANDAN,
        FormatPick::CONSTRUCTED,
        FormatPick::COMMANDER,
    ];
    let stories: std::collections::BTreeMap<String, Story> =
        serde_json::from_str(include_str!("../../stories/module-menus.json")).unwrap();
    for name in ["empty", "populated", "unavailable"] {
        let story = &stories[name];
        let menu = menu(&story.installed, &story.decks_for).unwrap();
        let more = name == "populated";
        assert_eq!(menu.primary, core, "{name}");
        assert_eq!(menu.more, more.then_some(OUTSIDE).as_slice(), "{name}");
        for compact in [false, true] {
            let card = Card::fit(Window::default(), compact);
            let buttons = |page| {
                let mut actions = Vec::new();
                choices(&formats(card, &words, &menu, page, options), &mut actions);
                actions
            };
            let mut solo = vec![visit(Page::Draft)];
            solo.extend(core.map(|mode| visit(Page::Format(mode))));
            let mut host = vec![
                Message::Host(core[0], MatchOptions::default()),
                Message::Host(core[1], options),
                Message::Host(core[2], MatchOptions::default()),
            ];
            if more {
                solo.push(visit(Page::MoreSinglePlayer));
                host.push(visit(Page::MoreHostGame));
                assert_eq!(
                    buttons(Page::MoreSinglePlayer),
                    [visit(Page::Format(OUTSIDE))]
                );
                assert_eq!(
                    buttons(Page::MoreHostGame),
                    [Message::Host(OUTSIDE, MatchOptions::default())]
                );
            }
            assert_eq!(buttons(Page::SinglePlayer), solo, "{name}");
            assert_eq!(buttons(Page::HostGame), host, "{name}");
        }
    }
}
