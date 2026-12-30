use vellum_module_client::{
    BadgePlacement, CommanderDamage, ObjectId, ObjectView, Side, ZoneName, bind_places,
};
use vellum_module_client_testing::{english_with, player_view};
use vellum_module_commander_client::REGISTRATION;

fn english(message: &vellum_module_client::Msg) -> String {
    english_with(&REGISTRATION, message)
}

#[test]
fn four_seats_keep_damage_by_recipient_and_pager_count_by_owner() {
    let mut view = player_view(&[40; 4]).unwrap();
    let third = Side::new(2);
    let fourth = Side::new(3);
    let sources = [
        (ObjectId(7), Side::OPPONENT, 15),
        (ObjectId(2), Side::OPPONENT, 4),
        (ObjectId(9), third, 6),
    ];
    for (slot, owner, amount) in sources {
        view.objects.push(ObjectView::card(
            slot,
            "Leader",
            ZoneName::Battlefield,
            fourth,
            owner,
        ));
        view.players
            .you_mut()
            .commander_damage
            .push(CommanderDamage { from: slot, amount });
    }
    view.players
        .at_mut(fourth)
        .commander_damage
        .push(CommanderDamage {
            from: sources[2].0,
            amount: 12,
        });
    bind_places(&mut view, &[REGISTRATION]);
    let received: Vec<_> = view.seat_badges(Side::YOU).collect();
    assert_eq!(
        received.iter().map(|badge| badge.card).collect::<Vec<_>>(),
        sources.map(|(slot, _, _)| Some(slot))
    );
    assert_eq!(english(&received[0].text), "15");
    assert_eq!(english(&received[0].tip), "Commander damage");
    assert!(received[0].warning);
    assert!(!received[1].warning);
    let [last] = view.seat_badges(fourth).collect::<Vec<_>>()[..] else {
        panic!("expected one damage plate");
    };
    assert_eq!(english(&last.text), "12");
    let BadgePlacement::Plate { name, .. } = &last.placement else {
        panic!("expected a plate");
    };
    assert_eq!(english(name), "Opponent 3's commander damage from Leader");
    for (side, amount) in [(Side::OPPONENT, "19"), (third, "6")] {
        let [badge] = view.seat_badges(side).collect::<Vec<_>>()[..] else {
            panic!("expected one pager total");
        };
        assert!(matches!(badge.placement, BadgePlacement::Pager { .. }));
        assert_eq!(english(&badge.text), amount);
    }

    bind_places(&mut view, &[]);
    assert!(view.places.is_none());
}

#[test]
fn tax_follows_the_visible_command_object() {
    let mut view = player_view(&[40; 4]).unwrap();
    let side = Side::new(3);
    let first = ObjectId(8);
    let second = ObjectId(2);
    let hidden = ObjectId(6);
    let earlier = ObjectId(4);
    let player = view.players.at_mut(side);
    player.command.extend([first, second, hidden, earlier]);
    player.commander_tax.extend([2, 6, 4, 8]);
    view.objects.extend([
        ObjectView::card(second, "Partner", ZoneName::Command, side, side),
        ObjectView::card(first, "Leader", ZoneName::Command, side, side),
        ObjectView::hidden(hidden, ZoneName::Command, side, side),
        ObjectView::card(earlier, "Earlier", ZoneName::Battlefield, side, side),
    ]);
    bind_places(&mut view, &[REGISTRATION]);
    let places = view.places.as_ref().unwrap();
    assert_eq!(places.labels.len(), 2);
    for (object, amount) in view.objects.iter().zip(["+6", "+2"]) {
        let label = places
            .labels
            .iter()
            .find(|label| label.applies_to(object))
            .unwrap();
        assert_eq!(english(&label.text), amount);
    }
    assert!(REGISTRATION.object_label(&view, hidden).is_none());
    assert!(REGISTRATION.object_label(&view, earlier).is_none());
    bind_places(&mut view, &[]);
    assert!(view.places.is_none());
}
