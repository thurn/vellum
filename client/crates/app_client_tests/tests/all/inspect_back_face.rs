//! The back face that the inspector shows beside a front face that can transform.

use vellum_protocol::protocol::{CardType, Side, ZoneName};

use crate::inspect::{hover, page, table};

const BACK: &str = "region \"Transforms Into: Consuming Sepulcher\"";

/// The generic checks see that the panels fit, not which face stands beside which. A modal
/// double-faced card does not transform, so it has no second panel.
#[test]
fn a_front_face_that_can_transform_shows_the_back_face_beside_it() {
    let mut view = table();
    let blade = view.card(ZoneName::Battlefield, Side::YOU, "Tithing Blade");
    blade.types = vec![CardType::Artifact];
    blade.other_face = Some("Consuming Sepulcher".to_owned());
    let blade = blade.slot;
    let held = view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
    held.other_face = Some("Consuming Sepulcher".to_owned());
    let held = held.slot;
    let modal = view.card(ZoneName::Battlefield, Side::YOU, "Fell the Profane");
    modal.types = vec![CardType::Creature];
    modal.other_face = Some("Fell Mire".to_owned());
    let modal = modal.slot;
    let mut page = page(&view);
    for slot in [blade, held] {
        hover(&mut page, &format!("card #{}", slot.0));
        page.still();
        page.find(BACK);
        page.find("text \"Transforms Into\"");
    }
    hover(&mut page, &format!("card #{}", modal.0));
    page.find("region \"Fell the Profane, inspected\"");
    assert!(page.try_find("text \"Transforms Into\"").is_err());
}
