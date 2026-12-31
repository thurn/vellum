use std::collections::BTreeSet;

use kit_base::data::profiles::SizeClass;
use vellum_inspect::cli::words::{self as word_counts, prompt_count};
use vellum_inspect::{pages, recordings};
use vellum_messages::Msg;
use vellum_protocol::prompt::{
    ButtonId, ButtonKind, PartName, PromptButton, PromptView, Purpose, ShapeBody, shape_name,
};
use vellum_protocol::protocol::{Side, Status};
use vellum_words::Words;

fn screens_file() -> serde_json::Value {
    let text = vellum_test_files::read_to_string("data/client/screens.json")
        .expect("the screens file is readable");
    serde_json::from_str(&text).expect("the screens file is JSON")
}

/// The recordings `data/client/screens.json` names, in its order.
fn listed_recordings() -> Vec<String> {
    screens_file()["screens"]
        .as_array()
        .expect("the screens file lists screens")
        .iter()
        .map(|screen| {
            screen["recording"]
                .as_str()
                .expect("each screen names its recording")
                .to_owned()
        })
        .collect()
}

#[test]
fn every_recording_the_screens_file_names_is_listed() {
    let names: Vec<String> = recordings::names()
        .expect("the recordings pack is readable")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let recordings = listed_recordings();
    assert_eq!(recordings.len(), 9);
    for recording in recordings {
        assert!(
            names.contains(&recording),
            "`just client list` does not list {recording:?}"
        );
    }
}

/// The screens file names a recording for every native prompt shape. Each recording
/// contains that prompt body for the first seat, where the client can render it.
#[test]
fn the_screens_file_names_a_fixture_for_every_prompt_shape() {
    let screens = screens_file();
    let listed = screens["prompt_shapes"]
        .as_object()
        .expect("the screens file has prompt_shapes");
    let shapes: BTreeSet<_> = Purpose::ALL
        .iter()
        .map(|purpose| shape_name(purpose.shape()))
        .collect();
    assert_eq!(
        listed.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        shapes,
        "prompt_shapes must name every native prompt shape"
    );
    for (shape, recording) in listed {
        let recording = recording.as_str().expect("each shape names a recording");
        let messages =
            pages::shared_recording(recording, Side::YOU).unwrap_or_else(|why| panic!("{why}"));
        let views = messages
            .views()
            .unwrap_or_else(|why| panic!("{recording}: {why}"));
        assert!(
            views.iter().any(|update| matches!(
                &update.view.status,
                Status::Deciding { decision }
                    if decision.prompt.body.shape().map(shape_name) == Some(shape.as_str())
            )),
            "{recording:?} contains no {shape:?} prompt for the first seat"
        );
    }
}

/// A change that adds text to a prompt changes the counts file, so it shows in the diff.
#[test]
fn the_prompt_word_counts_file_is_up_to_date() {
    let counts = word_counts::counts().unwrap_or_else(|why| panic!("{why}"));
    let saved = vellum_test_files::read_to_string("data/client/prompt-words.json")
        .expect("the word counts file is readable");
    assert_eq!(
        saved,
        word_counts::file_text(&counts),
        "data/client/prompt-words.json is out of date: run `just client words --update`. \
         More words are allowed; name in the commit what was tried before the word \
         (position, motion, light, sound, icon, number)."
    );
}

#[test]
fn names_and_costs_add_no_words_and_a_longer_label_adds_its_words() {
    let count = |title: Msg, label: Msg| {
        let button = PromptButton {
            id: ButtonId::Confirm,
            label,
            caption: Msg::default(),
            enabled: true,
            primary: true,
            kind: ButtonKind::default(),
        };
        let prompt = PromptView::new(
            Purpose::ALL[0],
            PartName::Pick,
            title,
            vec![button],
            ShapeBody::Candidates,
        );
        prompt_count(&Words::english(), &prompt)
    };
    let short = count(Msg::default(), Msg::prompt_candidate_mulligan());
    assert_eq!(short, 1);
    assert_eq!(
        count(Msg::default(), Msg::prompt_candidate_free_mulligan()),
        2
    );
    // "Cast { $card }" and "Pay { $cost }?" each say one word of their own.
    for card in ["Shock", "Asmoranomardicadaistinaculdacar the Great"] {
        let title = Msg::prompt_candidate_cast(card);
        assert_eq!(count(title, Msg::prompt_candidate_mulligan()), short + 1);
    }
    for cost in ["{R}", "{2}{W}{W}"] {
        let title = Msg::prompt_pay_cost_yes(cost);
        assert_eq!(count(title, Msg::prompt_candidate_mulligan()), short + 1);
    }
}

/// Each screen the screens file marks built shows in its recording: at the moment its `at`
/// names, the tree printout has the line its `shows` names. A screen marked built that its
/// recording does not show would count in the parity list without being there.
#[test]
fn every_built_screen_shows_in_its_recording() {
    let file = screens_file();
    for screen in file["screens"]
        .as_array()
        .expect("the screens file lists screens")
    {
        let name = screen["name"].as_str().expect("each screen has a name");
        if screen["built"] != serde_json::Value::Bool(true) {
            continue;
        }
        assert_shows(name, screen);
    }
}

/// Asserts that the recording `entry` names shows the tree line its `shows` names at the
/// moment its `at` names, in the usual desktop window, once the actions its optional `do` lists
/// (as `just client tree --do` takes them, such as `hover card #8`) are done there in order. It is
/// seen from the player's seat, or from the opponent's where its optional `seat` is
/// `"opponent"`. The table is first let come to rest, unless its optional `still` is `false`,
/// which shows a moment of an animation as `just client tree --at` does. `name` says which entry
/// failed. The screens file's built screens and the conventions files' entries are both held
/// to this.
///
/// Its optional `layout`, `"phone"`, plays it in the phone layout's first window instead. The
/// whole tree is read, as `just client tree --full` prints it, and `shows` may name a line with
/// or without its numeric id and box, which change with any change to the recording or the
/// layout: `card "Island" battlefield.yours.lands interactive tapped` matches the line
/// `card "Island" #8 battlefield.yours.lands 140,573 121x133 interactive tapped`.
fn assert_shows(name: &str, entry: &serde_json::Value) {
    use std::str::FromStr;

    use app_client::driver::{Action, Moment};
    use kit_ui::input::Size;

    let field = |key: &str| {
        entry[key]
            .as_str()
            .unwrap_or_else(|| panic!("{name} names no `{key}`"))
    };
    let (recording, at, shows) = (field("recording"), field("at"), field("shows"));
    let (layout, size) = match entry["layout"].as_str() {
        None | Some("desktop") => (
            SizeClass::Regular,
            Size {
                width: 1600.0,
                height: 900.0,
            },
        ),
        Some("phone") => (
            SizeClass::Compact,
            vellum_inspect::pages::Windows::Class(SizeClass::Compact).windows()[0].size,
        ),
        Some(other) => panic!("{name}: `layout` is \"desktop\" or \"phone\", not {other:?}"),
    };
    let seat = match entry["seat"].as_str() {
        None | Some("you") => Side::YOU,
        Some("opponent") => Side::OPPONENT,
        Some(other) => panic!("{name}: `seat` is \"you\" or \"opponent\", not {other:?}"),
    };
    let still = entry["still"].as_bool().unwrap_or(true);
    let mut page = vellum_inspect::pages::page(recording, seat, layout, size)
        .unwrap_or_else(|why| panic!("{name}: {why}"));
    let moment = Moment::from_str(at).unwrap_or_else(|why| panic!("{name}: {at}: {why:?}"));
    page.seek(&moment)
        .unwrap_or_else(|why| panic!("{name}: {why}"));
    if still {
        page.still();
    }
    let actions = entry["do"].as_array().map_or(&[][..], Vec::as_slice);
    for action in actions {
        let action = action
            .as_str()
            .unwrap_or_else(|| panic!("{name}: each action of `do` is a string"));
        let parsed =
            Action::from_str(action).unwrap_or_else(|why| panic!("{name}: {action}: {why:?}"));
        page.try_act(&parsed)
            .unwrap_or_else(|why| panic!("{name}: {action}: {why}"));
        if still {
            page.still();
        }
    }
    // The short tree names only the first few cards of a crowded place.
    let options = kit_probe::agent::TreeOptions {
        full: true,
        ..kit_probe::agent::TreeOptions::default()
    };
    let tree =
        kit_probe::agent::tree(page.frame(), &options).expect("the whole tree needs no locator");
    let bare = without_ids_and_boxes(&tree);
    assert!(
        tree.contains(shows) || bare.lines().any(|line| line.contains(shows)),
        "{name}: {recording} at {at} shows no {shows}:\n{tree}"
    );
}

/// `tree` with each line's numeric id (`#8`) and box (`140,573 121x133`) taken out.
fn without_ids_and_boxes(tree: &str) -> String {
    let lines: Vec<String> = tree
        .lines()
        .map(|line| {
            let indent = &line[..line.len() - line.trim_start().len()];
            let words: Vec<&str> = line
                .split(' ')
                .filter(|word| {
                    !(word.is_empty() || is_id(word) || is_pair(word, ',') || is_pair(word, 'x'))
                })
                .collect();
            indent.to_owned() + &words.join(" ")
        })
        .collect();
    lines.join("\n")
}

/// Whether `word` is a tree line's numeric id, as `#8`.
fn is_id(word: &str) -> bool {
    word.strip_prefix('#').is_some_and(is_number)
}

/// Whether `word` is two numbers joined by `between`: a box's corner (`140,-573`) or its size
/// (`121x133`).
fn is_pair(word: &str, between: char) -> bool {
    word.split_once(between).is_some_and(|(a, b)| {
        is_number(a.trim_start_matches('-')) && is_number(b.trim_start_matches('-'))
    })
}

/// Whether `text` is one or more decimal digits.
fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
