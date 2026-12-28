//! A copy can start with different numbers from those on its card.

use app_client::{Client, Config, Input};
use kit_base::tokens::{
    badge::{PLAQUE_IDLE_INK, PLAQUE_INK},
    color::{STAT_DOWN_INK, STAT_UP_INK},
};
use kit_frame::frame::Material;
use kit_ui::input::{Input as DeviceInput, Insets, Size};
use vellum_card_records::{TokenMakers, card_records_among};
use vellum_protocol::protocol::{CardType, PowerToughness, Side, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

// The generic table checks see a legible plaque even when its ink suggests damage.
// Read the glyphs of the only plaque in the frame, including its slash.
fn plaque(copy_pt: Option<[i8; 2]>, power: i64, toughness: i64, damage: i64) -> Vec<[u8; 4]> {
    let name = "Thundertrap Trainer";
    let mut view = ViewBuilder::new();
    let token = view.card(ZoneName::Battlefield, Side::YOU, name);
    token.types = vec![CardType::Creature];
    token.token = true;
    token.copy_pt = copy_pt;
    token.pt = Some(PowerToughness { power, toughness });
    token.damage = damage;
    inks(name, view)
}

/// The inks of the glyphs on the plaques of `view`, whose only card is `name`.
fn inks(name: &str, mut view: ViewBuilder) -> Vec<[u8; 4]> {
    view.script(ScriptBuilder::reset().build());

    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1440.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Cards(Box::new(card_records_among(
        [name],
        TokenMakers::NONE,
    ))));
    client.handle(Input::Update(Box::new(view.update())));
    crate::flat_layer::fill_glyphs(&mut client);
    client
        .frame(0)
        .draws
        .iter()
        .filter(|d| {
            d.material == Material::Glyph as u8
                && [PLAQUE_INK, PLAQUE_IDLE_INK, STAT_DOWN_INK, STAT_UP_INK].contains(&d.tint)
        })
        .map(|d| d.tint)
        .collect()
}

#[test]
fn offspring_plaque_compares_each_digit_to_the_copy() {
    let offspring = Some([1, 1]);
    assert_eq!(plaque(offspring, 1, 1, 0), [PLAQUE_INK; 3]);
    assert_eq!(
        plaque(offspring, 2, 2, 0),
        [STAT_UP_INK, PLAQUE_INK, STAT_UP_INK]
    );
    assert_eq!(plaque(None, 1, 2, 0), [PLAQUE_INK; 3]);
    for (copy_pt, toughness, damage) in [
        (None, 1, 0),
        (None, 2, 1),
        (Some([1, 3]), 2, 0),
        (offspring, 2, 1),
    ] {
        assert_eq!(
            plaque(copy_pt, 1, toughness, damage),
            [PLAQUE_INK, PLAQUE_INK, STAT_DOWN_INK]
        );
    }
}

/// One stays with no loyalty while its player controls Sanctum Lurker, and its badge says 0.
#[test]
fn a_planeswalker_with_no_loyalty_shows_one_digit() {
    let name = "Jace Beleren";
    let mut view = ViewBuilder::new();
    view.card(ZoneName::Battlefield, Side::YOU, name).types = vec![CardType::Planeswalker];
    assert_eq!(inks(name, view), [PLAQUE_INK]);
}

/// A player reads from the ink whether a Vehicle is crewed.
#[test]
fn a_vehicle_shows_grey_stats_until_it_is_a_creature() {
    let vehicle = |types: &[CardType], pt| {
        let name = "Irontread Crusher";
        let mut view = ViewBuilder::new();
        let card = view.card(ZoneName::Battlefield, Side::YOU, name);
        card.types = types.to_vec();
        card.pt = pt;
        inks(name, view)
    };
    assert_eq!(vehicle(&[CardType::Artifact], None), [PLAQUE_IDLE_INK; 3]);
    let crewed = Some(PowerToughness {
        power: 6,
        toughness: 6,
    });
    assert_eq!(
        vehicle(&[CardType::Artifact, CardType::Creature], crewed),
        [PLAQUE_INK; 3]
    );
}
