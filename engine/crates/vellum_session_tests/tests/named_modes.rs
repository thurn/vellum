//! Modes with a name and no cost, as Secret Identity's "Conceal" and "Reveal", in the chooser
//! that casting the spell opens.

use vellum_cards::names::{ISLAND, SECRET_IDENTITY, WETLAND_SAMBAR};
use vellum_scenario::{P0, Scenario};
use vellum_session::prompt::ShapeBody;
use vellum_session::protocol::{Side, ZoneName};

use crate::play::Play;

/// A mode with a name and no cost sends the name by itself, which its card in the chooser
/// shows as the title. Its text says no cost.
#[test]
fn a_named_mode_sends_its_name_for_the_title() {
    let mut play = Play::scenario(
        &Scenario::new("Secret Identity offers its modes")
            .battlefield(P0, &[ISLAND, WETLAND_SAMBAR])
            .hand(P0, &[SECRET_IDENTITY]),
    );
    let card = play.named(SECRET_IDENTITY, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    let ShapeBody::Mode {
        selection: Some(selection),
        ..
    } = &play.decision().prompt.body
    else {
        panic!("casting should offer the modes: {}", play.prompt());
    };
    for (option, name) in selection.options.iter().zip(["Conceal", "Reveal"]) {
        assert_eq!(option.name.as_deref(), Some(name));
        assert_eq!(option.additional_cost, None);
        let label = crate::common::english(&option.label);
        let start = format!("{name} \u{2014} Until end of turn, ");
        assert!(label.starts_with(&start), "{label}");
    }
}
