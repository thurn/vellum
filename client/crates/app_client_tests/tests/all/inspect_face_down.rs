//! What the inspector reads out for a face-down permanent whose effect listed a type for it.

use vellum_protocol::protocol::{CardType, Facing, PowerToughness, Side, ZoneName};

use super::inspect::{hover, page, table};

/// The face of a face-down permanent names the subtype its effect listed, and a face-down land has
/// no power or toughness.
#[test]
fn a_face_down_card_is_read_with_the_type_its_effect_listed() {
    for (types, line, power) in [
        (
            vec![CardType::Artifact, CardType::Creature],
            "Artifact Creature \u{2014} Cyberman",
            Some("2"),
        ),
        (vec![CardType::Land], "Land \u{2014} Forest", None),
    ] {
        let mut view = table();
        let card = view.card(
            ZoneName::Battlefield,
            Side::OPPONENT,
            "Unyielding Gatekeeper",
        );
        card.name = None;
        card.types = types;
        card.facing = Facing::Down;
        card.pt = power.map(|_| PowerToughness {
            power: 2,
            toughness: 2,
        });
        card.face_down_type = Some(line.to_owned());
        let slot = card.slot;
        let object = card.clone();
        let mut page = page(&view);
        hover(&mut page, &format!("card #{}", slot.0));
        page.find("region \"Face Down Card, inspected\"");
        let faces = page.faces();
        let face = faces.find_object(&object).and_then(|face| faces.get(face));
        let text = &face.expect("a listed face").text;
        assert_eq!(text.type_line, line);
        assert_eq!(text.power.as_deref(), power);
    }
}
