use vellum_module_client::{
    ClientRegistration, Msg, ObjectId, ObjectView, PlayerState, PlayerView, SeatBadge, Side,
    ZoneName,
};

const SLOT: ObjectId = ObjectId(31);
const EMPTY: ClientRegistration = ClientRegistration::new("sample");
const TABLE: ClientRegistration = ClientRegistration {
    seat_badges: Some(seat_badges),
    object_label: Some(object_label),
    ..EMPTY
};

fn seat_badges(view: &PlayerView, side: Side) -> Vec<SeatBadge> {
    vec![SeatBadge {
        key: "life".to_owned(),
        card: None,
        text: Msg::hud_badge_count(view.players.at(side).life),
        tip: Msg::literal("Life"),
        warning: false,
    }]
}

fn object_label(view: &PlayerView, slot: ObjectId) -> Option<Msg> {
    let object = view.objects.iter().find(|object| object.slot == slot)?;
    object.name.as_deref().map(Msg::literal)
}

#[test]
fn empty_client_registration_contributes_no_places() {
    let mut view = PlayerView::neutral(PlayerState::neutral(12), PlayerState::neutral(21));
    view.objects.push(ObjectView::card(
        SLOT,
        "Sample card",
        ZoneName::Hand,
        Side::YOU,
        Side::YOU,
    ));
    assert!(EMPTY.seat_badges(&view, Side::YOU).is_empty());
    assert_eq!(EMPTY.object_label(&view, SLOT), None);
}

#[test]
fn table_providers_read_only_the_supplied_viewers_projection() {
    let first = PlayerState::neutral(12);
    let second = PlayerState::neutral(21);
    let mut owner = PlayerView::neutral(first.clone(), second.clone());
    owner.objects.push(ObjectView::card(
        SLOT,
        "Sample card",
        ZoneName::Hand,
        Side::YOU,
        Side::YOU,
    ));
    let mut opponent = PlayerView::neutral(second, first);
    opponent.objects.push(ObjectView::hidden(
        SLOT,
        ZoneName::Hand,
        Side::OPPONENT,
        Side::OPPONENT,
    ));

    assert_eq!(TABLE.id.as_str(), "sample");
    assert_eq!(
        TABLE.seat_badges(&owner, Side::YOU)[0].text,
        Msg::hud_badge_count(12)
    );
    assert_eq!(
        TABLE.seat_badges(&opponent, Side::YOU)[0].text,
        Msg::hud_badge_count(21)
    );
    assert_eq!(
        TABLE.object_label(&owner, SLOT),
        Some(Msg::literal("Sample card"))
    );
    assert_eq!(TABLE.object_label(&opponent, SLOT), None);
}
