use vellum_module_client::{ClientRegistration, Msg, PlayerView, SeatBadge, Side};
use vellum_module_client_testing::{english, player_view};

const TABLE: ClientRegistration = ClientRegistration {
    seat_badges: Some(seat_badges),
    ..ClientRegistration::new("sample")
};

fn seat_badges(view: &PlayerView, side: Side) -> Vec<SeatBadge> {
    let count = view.players.at(side).life;
    vec![SeatBadge {
        key: "life".to_owned(),
        card: None,
        text: Msg::hud_badge_count(count),
        tip: Msg::literal("Life"),
        warning: count < 5,
        placement: vellum_module_client::BadgePlacement::Both,
    }]
}

#[test]
fn client_fixture_renders_a_typed_badge_message_for_a_later_seat() {
    let view = player_view(&[20, 18, 7, 4, 12, 16]).unwrap();
    let badges = TABLE.seat_badges(&view, Side::new(3));
    assert_eq!(badges.len(), 1);
    assert!(badges[0].warning);
    assert_eq!(english(&badges[0].text), "x4");
}

#[test]
fn client_fixture_rejects_unsupported_seat_counts() {
    assert!(player_view(&[20]).is_none());
    assert!(player_view(&[20; 7]).is_none());
    assert!(player_view(&[20; 2]).is_some());
}
