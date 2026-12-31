use vellum_cli::specs::{View, chosen, describe::reach, recording, trace};
use vellum_protocol::protocol::StackItem;
use vellum_protocol::script::Act;
use vellum_session::ipc::FixtureMessage;
use vellum_session::protocol::ViewDigest;

use crate::common::TEST;
use vellum_cli::specs::script::*;

/// Counterspell's first moment, from both seats: every view is numbered, the first shown
/// at once, and the spell's flight to the stack is a step in each seat's script.
#[test]
fn a_moment_prints_each_seats_scripts_view_by_view() {
    let moment = &chosen(&TEST, &["Counterspell".to_owned()]).unwrap()[0].moments()[0];
    for view in View::ALL {
        let text = text(&TEST, moment, view).unwrap();
        assert!(text.starts_with("-- view 1 (shown at once)"), "{text}");
        assert!(text.contains("\n-- view 2 "), "{text}");
        assert!(
            text.lines()
                .any(|l| l.contains("fly ") && l.contains("(Counterspell) hand>stack")),
            "{text}"
        );
    }
}

/// The digest covers every view in order, including the opening script and the
/// final decision. The recording and the public trace must show the same play.
#[test]
fn discovery_hashes_the_whole_trace_for_each_seat() {
    let spec = chosen(&TEST, &["Counterspell".to_owned()]).unwrap()[0];
    let moment = &spec.moments()[0];
    for view in View::ALL {
        let (last, shown) = trace(&TEST, moment, view).unwrap();
        assert!(shown.len() > 1);
        assert_eq!(shown.last(), Some(&last));
        assert_eq!(reach(&TEST, moment, view).unwrap(), last);

        let messages = recording(&TEST, moment, view).unwrap();
        assert_eq!(messages.len(), shown.len());
        for (message, expected) in messages.iter().zip(&shown) {
            let FixtureMessage::Event { payload, .. } = message else {
                panic!("expected a game update");
            };
            assert_eq!(payload["view"], serde_json::to_value(expected).unwrap());
        }

        let played = spec
            .played()
            .iter()
            .find(|p| p.name == moment.name && p.view == view)
            .unwrap();
        let mut digest = ViewDigest::default();
        digest.add(&serde_json::to_vec(&shown).unwrap());
        assert_eq!(played.digest, digest.finish());
    }
}

/// Control Magic's scenario resolves the Aura before the opponent answers it with
/// Metamorphose. The moment's scripts keep that `Resolve`: from both seats Metamorphose is
/// cast only once Control Magic has resolved, and it puts the Aura, not an Island, on top
/// of the library. A permanent put into a library appears there, face up, rather than
/// dissolving in place (`TbrYIs2juCw 1:09:04.55`), and the creature then slides back.
#[test]
fn a_scenarios_resolve_holds_the_response_and_a_tucked_permanent_appears() {
    let spec = &chosen(&TEST, &["Control Magic".to_owned()]).unwrap()[0];
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "the-creature-returns-when-control-magic-leaves")
        .expect("the moment");
    for view in View::ALL {
        let text = text(&TEST, moment, view).unwrap();
        let line = |needle: &str| text.lines().position(|l| l.contains(needle));
        let resolved = line("(Control Magic) stack>battlefield").expect(&text);
        let cast = line("(Metamorphose) hand>stack").expect(&text);
        assert!(resolved < cast, "{text}");
        let tucked = line("appear #8 (Control Magic) battlefield>library").expect(&text);
        assert!(
            !text
                .lines()
                .any(|l| l.contains("vanish") && l.contains(">library")),
            "{text}"
        );
        let back = text
            .lines()
            .skip(tucked)
            .any(|l| l.contains("(Wetland Sambar) battlefield>battlefield"));
        assert!(back, "{text}");
    }
}

/// The opponent could cast Unmake before earthbend resolved, when only the Cub was a
/// creature. Both seats should see the land get its counter before Unmake goes on the stack.
#[test]
fn a_response_waits_for_the_targeted_enters_trigger_to_resolve() {
    let spec = chosen(&TEST, &["Badgermole Cub".to_owned()]).unwrap()[0];
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "an-earthbent-land-exiled-by-unmake-returns-tapped")
        .expect("the land exiled by Unmake");
    for view in View::ALL {
        let text = text(&TEST, moment, view).unwrap();
        let line = |needle: &str| text.lines().position(|l| l.contains(needle));
        let bent = line("(earthbend)").expect(&text);
        let cast = line("(Unmake) hand>stack").expect(&text);
        let returned = line("(Mountain) exile>battlefield").expect(&text);
        assert!(bent < cast && cast < returned, "{text}");
    }
}

/// Balustrade Spy's trigger can resolve before either script gets priority. The response must
/// still wait for that trigger, not for Narcomoeba's, which it puts on the stack.
#[test]
fn a_response_to_a_second_trigger_does_not_wait_for_it_to_resolve() {
    let spec = chosen(&TEST, &["Narcomoeba".to_owned()]).unwrap()[0];
    let name = "exiled-from-the-graveyard-before-its-ability-resolves-stays-exiled";
    let moment = spec.moments().iter().find(|m| m.name == name);
    let moment = moment.unwrap_or_else(|| panic!("no {name}: {:?}", spec.dropped()));
    for view in View::ALL {
        let text = text(&TEST, moment, view).unwrap();
        let line = |needle: &str| text.lines().position(|l| l.contains(needle));
        let trigger = line("(Narcomoeba, triggered)").expect(&text);
        let response = line("(Tormod's Crypt, activated)").expect(&text);
        assert!(trigger < response, "{text}");
    }
}

/// The land token disappears in exile. Both seats still see the delayed trigger resolve.
#[test]
fn an_earthbent_token_leaves_a_return_trigger() {
    let spec = chosen(&TEST, &["Badgermole Cub".to_owned()]).unwrap()[0];
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name == "an-earthbent-land-token-cannot-return-after-unmake-exiles-it")
        .expect("the land token exiled by Unmake");
    for view in View::ALL {
        let text = text(&TEST, moment, view).unwrap();
        assert!(text.contains("(earthbend)"), "{text}");
        let (_, shown) = trace(&TEST, moment, view).unwrap();
        let mut steps = shown
            .iter()
            .flat_map(|v| &v.script)
            .flat_map(|s| s.beats.iter().flatten());
        let returned = steps.any(|step| {
            matches!(
                &step.act,
                Act::Emerge {
                    item: StackItem::Ability { source: None, name, title: Some(title), .. },
                    ..
                } if name == "Mountain" && title == "Earthbend"
            )
        });
        assert!(returned, "{text}");
        assert!(!text.contains("(Mountain) exile>battlefield"), "{text}");
    }
}

/// A spec whose scenario taps Svyelunite Temple, a land with a mana ability that sacrifices
/// it, plays: the session's stand-in once panicked on the Temple's `Activate` option, listed
/// among the mana activations at priority, and the moment was skipped.
#[test]
fn a_land_that_sacrifices_for_mana_does_not_stop_a_spec() {
    let spec = &chosen(&TEST, &["Control Magic".to_owned()]).unwrap()[0];
    let moment = spec
        .moments()
        .iter()
        .find(|m| m.name.starts_with("s-stolen-dandn-is-sacrificed"))
        .expect("the moment with Svyelunite Temple");
    for view in View::ALL {
        text(&TEST, moment, view).unwrap();
    }
}

/// Heart of Bogardan has left the battlefield by the time its trigger is on the stack, so the
/// entry itself has to say how much damage it will deal. Both players only pass, so the table
/// draws the entry from the views' animation steps, built after it has resolved.
#[test]
fn a_departed_sources_trigger_shows_the_x_it_will_deal() {
    fn targeted_texts(value: &serde_json::Value, texts: &mut Vec<String>) {
        let targeted = value["targets"].as_array().is_some_and(|t| !t.is_empty());
        if targeted && value["name"] == "Heart of Bogardan" {
            texts.push(value["text"].as_str().unwrap_or_default().to_owned());
        }
        let fields = value.as_object().into_iter().flat_map(|o| o.values());
        for part in fields.chain(value.as_array().into_iter().flatten()) {
            targeted_texts(part, texts);
        }
    }
    let spec = chosen(&TEST, &["Heart of Bogardan".to_owned()]).unwrap()[0];
    let moment = &spec.moments()[0];
    for view in View::ALL {
        let (_, shown) = trace(&TEST, moment, view).unwrap();
        let mut texts = Vec::new();
        targeted_texts(&serde_json::to_value(&shown).unwrap(), &mut texts);
        assert!(!texts.is_empty());
        for text in texts {
            assert!(text.starts_with("X=4\n"), "{text:?}");
        }
    }
}
