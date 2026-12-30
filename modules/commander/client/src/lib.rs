//! Commander contributions to the shared table and phone pager.

use vellum_module_client::{
    BadgePlacement, ClientRegistration, Msg, ObjectId, PlayerView, SeatBadge, Side, ZoneName,
};

/// Typed messages from this module’s Fluent files.
pub mod words {
    use vellum_module_client as message_api;

    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub static REGISTRATION: ClientRegistration = ClientRegistration {
    words: Some(vellum_module_client::ModuleWords {
        module: "commander",
        files: words::files,
    }),
    seat_badges: Some(seat_badges),
    object_label: Some(object_label),
    ..ClientRegistration::new("commander")
};

fn seat_badges(view: &PlayerView, side: Side) -> Vec<SeatBadge> {
    let mut badges: Vec<_> = view
        .players
        .at(side)
        .commander_damage
        .iter()
        .map(|damage| {
            let source = view
                .objects
                .iter()
                .find(|object| object.slot == damage.from)
                .and_then(|object| object.printed_name())
                .map_or_else(
                    || words::unknown_damage_source(damage.from.to_string()).into(),
                    Msg::literal,
                );
            let name = match side.index() {
                0 => words::your_damage_plate(source),
                1 => words::opponent_damage_plate(source),
                n => words::numbered_damage_plate(n.to_string(), source),
            };
            SeatBadge {
                key: format!("damage-{}", damage.from),
                card: Some(damage.from),
                text: words::damage_count(damage.amount.to_string()).into(),
                tip: words::damage_tip().into(),
                // CR 903.10a loses the game at 21. Warn a few points earlier.
                warning: damage.amount >= 15,
                placement: BadgePlacement::Plate {
                    fallback: words::damage_fallback().into(),
                    name: name.into(),
                },
            }
        })
        .collect();

    if side != Side::YOU {
        let total: i64 = view
            .players
            .you()
            .commander_damage
            .iter()
            .filter(|damage| {
                view.objects
                    .iter()
                    .any(|object| object.slot == damage.from && object.owner == side)
            })
            .map(|damage| i64::from(damage.amount))
            .sum();
        if total > 0 {
            badges.push(SeatBadge {
                key: "pager-damage".to_owned(),
                card: None,
                text: words::damage_count(total.to_string()).into(),
                tip: words::damage_tip().into(),
                warning: true,
                placement: BadgePlacement::Pager {
                    name: words::pager_damage().into(),
                },
            });
        }
    }
    badges
}

fn object_label(view: &PlayerView, slot: ObjectId) -> Option<Msg> {
    let object = view.objects.iter().find(|object| object.slot == slot)?;
    object.printed_name()?;
    if object.zone != ZoneName::Command {
        return None;
    }
    let player = view.players.at(object.owner);
    let index = player.command.iter().position(|&card| card == slot)?;
    let tax = *player.commander_tax.get(index)?;
    (tax > 0).then(|| words::command_tax(tax.to_string()).into())
}
