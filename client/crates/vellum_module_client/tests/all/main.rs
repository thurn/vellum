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
        placement: vellum_module_client::BadgePlacement::Both,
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

#[test]
fn active_places_compose_for_visible_cards_only() {
    use vellum_module_client::bind_places;

    const SECOND: ClientRegistration = ClientRegistration {
        seat_badges: Some(|view, side| {
            let mut badges = seat_badges(view, side);
            badges[0].card = Some(ObjectId(32));
            badges
        }),
        object_label: Some(|_, slot| {
            assert_eq!(slot, SLOT, "a hidden card reached the label provider");
            Some(Msg::hud_command_tax(2))
        }),
        ..ClientRegistration::new("second")
    };
    let mut view = PlayerView::neutral(PlayerState::neutral(12), PlayerState::neutral(21));
    view.objects.push(ObjectView::card(
        SLOT,
        "Known",
        ZoneName::Hand,
        Side::YOU,
        Side::YOU,
    ));
    view.objects.push(ObjectView::hidden(
        ObjectId(32),
        ZoneName::Hand,
        Side::OPPONENT,
        Side::OPPONENT,
    ));
    bind_places(&mut view, &[TABLE, EMPTY, SECOND]);
    let badges: Vec<_> = view.seat_badges(Side::OPPONENT).collect();
    assert_eq!(badges.len(), 2);
    assert_eq!(badges[0].key, "sample:life");
    assert_eq!(badges[0].text, Msg::hud_badge_count(21));
    assert_eq!(badges[1].key, "second:life");
    assert_eq!(badges[1].card, None);
    let labels = &view.places.as_ref().unwrap().labels;
    assert_eq!(labels.len(), 2);
    assert_eq!(labels[0].text, Msg::literal("Known"));
    assert_eq!(labels[1].text, Msg::hud_command_tax(2));
    assert!(
        labels
            .iter()
            .all(|label| label.applies_to(&view.objects[0]))
    );
    bind_places(&mut view, &[]);
    assert!(view.places.is_none());
}
