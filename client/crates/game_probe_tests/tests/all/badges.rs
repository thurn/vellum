//! The badges drawn for battlefield permanents and piles.

use crate::common::{MS, empty_frame, frame, window};
use game_play::play::Show;
use game_probe::story::{Body, Story};
use game_table::table::Table;
use game_table::table::badges::{name_style, style};
use glam::{Vec2, Vec3};
use kit_frame::frame::{AnchorBox, ElementId, Frame, Material, outline_corners};
use kit_text::text::{Glyphs, Text, TypeStyle, glyph_key};
use kit_ui::input::{GlyphCell, GlyphKey, IconCell};
use kit_ui::widgets::icons::{LOCK, LOCK_SIDE};
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::{ObjectId, PlayerView, SessionId};
use vellum_protocol::testing::timing;

/// The window's physical pixels per logical point, as `common::window` sets it.
const SCALE: f32 = 2.0;

/// A show that has taken `update` with its badges and named counters shaped, every glyph of
/// both badge styles in the atlas on page 1 at the x of its number, and the lock on page 2.
pub(super) fn badged(mut show: Show, update: &GameUpdate) -> Show {
    show.push(Box::new(update.clone()), Vec::new());
    let mut wanted = Glyphs::default();
    show.shape_badges(&mut Text::new(), &mut wanted, SCALE);
    let _: Vec<GlyphKey> = wanted.drain_wanted().collect();
    let cells: Vec<GlyphCell> = [
        style(&crate::test_data::data().badges),
        name_style(&crate::test_data::data().badges),
    ]
    .into_iter()
    .flat_map(|style| {
        (0..2_000).map(move |glyph| GlyphCell {
            key: glyph_key(
                style.font.face(style.weight, style.italic),
                style,
                SCALE,
                glyph,
            ),
            rect: [glyph, 0, 16, 20],
            bearing: [0, -20],
        })
    })
    .collect();
    let badges = show.badges_mut();
    badges.add(1, &cells);
    badges.add_icons(
        2,
        &[IconCell {
            icon: LOCK,
            size: LOCK_SIDE,
            rect: [0, 0, 48, 48],
            shadow: 0,
        }],
    );
    show
}

/// The records of the table in `frame` drawn with `material`: the x of each one's atlas cell
/// and where its middle is in the table's space.
pub(super) fn table_records(frame: &Frame, material: Material) -> Vec<(u16, Vec3)> {
    frame.draws[..frame.layer as usize]
        .iter()
        .filter(|draw| draw.material == material as u8)
        .map(|draw| {
            let model = draw.model;
            (draw.uv[0], Vec3::new(model[3], model[7], model[11]))
        })
        .collect()
}

/// The glyphs `text` is shaped into in `style`.
pub(super) fn glyphs_of(text: &str, style: TypeStyle) -> Vec<u16> {
    let mut shaper = Text::new();
    let block = shaper.block(text, style, &[], None);
    block.glyphs.iter().map(|glyph| glyph.glyph).collect()
}

/// Asserts that the projected badge panels are disjoint and each contains its label.
fn assert_badges(frame: &Frame, show: &Show, expected: &[(u32, &str)]) {
    let camera = show.table().camera();
    let panels: Vec<_> = frame.draws[..frame.layer as usize]
        .iter()
        .filter(|draw| draw.material == Material::Panel as u8)
        .map(|draw| {
            AnchorBox::around(outline_corners(
                draw.model,
                [0.5, 0.5],
                frame.view_projection,
                camera.window.size,
            ))
        })
        .collect();
    for (index, panel) in panels.iter().enumerate() {
        for other in &panels[..index] {
            let apart = (panel.centre - other.centre)
                .abs()
                .cmpge(panel.half + other.half);
            assert!(
                apart.any(),
                "overlapping badge panels {panel:?} and {other:?}"
            );
        }
    }
    assert_eq!(panels.len(), expected.len(), "one panel per badge");
    let glyphs: Vec<_> = table_records(frame, Material::Glyph)
        .into_iter()
        .map(|(id, at)| (id, camera.to_screen(at)))
        .collect();
    let inside = |bounds: &AnchorBox, at: Vec2| (at - bounds.centre).abs().cmple(bounds.half).all();
    let drawn: Vec<_> = panels
        .iter()
        .map(|panel| {
            let mut glyphs: Vec<_> = glyphs.iter().filter(|(_, at)| inside(panel, *at)).collect();
            glyphs.sort_by(|(_, a), (_, b)| a.x.total_cmp(&b.x));
            let label = glyphs.into_iter().map(|&(id, _)| id).collect::<Vec<_>>();
            (panel.centre, label)
        })
        .collect();
    let style = style(&crate::test_data::data().badges);
    for &(slot, text) in expected {
        let card = AnchorBox::around(frame.corners(ElementId(slot)).expect("the card is drawn"));
        let expected = glyphs_of(text, style);
        assert!(
            drawn
                .iter()
                .any(|(at, glyphs)| *glyphs == expected && inside(&card, *at)),
            "expected {text} on card #{slot}, found {drawn:?}",
        );
    }
}

#[test]
fn stacked_tokens_share_a_stat_badge_until_their_stats_differ() {
    let story = Story::parse(include_str!(
        "../../../game_table/stories/stacked-token-stats.story"
    ))
    .expect("a valid table story");
    let Body::Table(table) = story.body else {
        panic!("expected a table story");
    };
    let [single, stacked, split] = table.views.as_slice() else {
        panic!("expected the second token to appear and then leave the pile");
    };
    // The wide window piles alike creatures only once their controller has seven creatures
    // (`MOST_CREATURES_UNPILED`), so there the player has five more, with no power and
    // toughness and so no badge. The narrow one piles them from the second copy.
    let update = |view: &PlayerView, crowded: bool| {
        let mut view = view.clone();
        if crowded {
            let beza = view.objects.iter().find(|o| o.slot == ObjectId(1)).cloned();
            let beza = beza.expect("Beza is on the battlefield");
            for slot in 20..25 {
                let mut other = beza.clone();
                other.slot = ObjectId(slot);
                other.name = Some(format!("Creature {slot}"));
                other.pt = None;
                view.battlefield.push(other.slot);
                view.objects.push(other);
            }
        }
        GameUpdate {
            session: SessionId(1),
            view,
        }
    };
    for (width, height) in [(1728.0, 1117.0), (393.0, 759.0)] {
        let crowded = width > height;
        let update = |view: &PlayerView| update(view, crowded);
        let mut show = badged(
            Show::new(Table::new(crate::test_data::data(), window(width, height))),
            &update(single),
        );
        let mut scratch = empty_frame();
        frame(&mut show, &mut scratch, 0);

        show.push(Box::new(update(stacked)), vec![timing(100.0)]);
        frame(&mut show, &mut scratch, MS);
        let arriving = frame(&mut show, &mut scratch, 51 * MS);
        assert!(!show.settled(), "the second token is still fading in");
        assert!(
            arriving.corners(ElementId(3)).is_some(),
            "both cards are drawn"
        );
        assert_badges(&arriving, &show, &[(1, "4/5"), (2, "1/1")]);
        let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
        assert!(show.settled(), "both tokens have settled");
        assert_badges(&drawn, &show, &[(1, "4/5"), (2, "1/1"), (2, "×2")]);

        show.push(Box::new(update(split)), vec![timing(0.0)]);
        frame(&mut show, &mut scratch, 1_001 * MS);
        let drawn = frame(&mut show, &mut scratch, 2_000 * MS);
        assert!(show.settled(), "the split has finished");
        assert_badges(&drawn, &show, &[(1, "4/5"), (2, "1/1"), (3, "2/3")]);
    }
}

fn replay_update(source: &str) -> GameUpdate {
    let story = Story::parse(source).expect("a valid replay story");
    let Body::Replay(messages) = story.body else {
        panic!("expected a replay story");
    };
    messages
        .into_iter()
        .rev()
        .find_map(|message| match message {
            vellum_protocol::ipc::FixtureMessage::Event { event, payload }
                if event == vellum_protocol::ipc::GAME_UPDATE =>
            {
                Some(serde_json::from_value(payload).expect("valid game update"))
            }
            _ => None,
        })
        .expect("a game update in the story")
}

/// Generic interface checks inspect `Frame::resolved` elements, which do not carry the protocol's
/// power/toughness or counter counts, and card badges are drawn directly as `Material::Panel` and
/// `Material::Glyph` records on the card's face. This focused test verifies the observable badge
/// glyphs drawn for the large-number stories on desktop and phone and for a creature whose badges
/// exceed the per-card draw record budget.
#[test]
fn large_values_render_full_badges_in_wide_and_narrow_windows() {
    for (source, width, height) in [
        (
            include_str!("../../../game_table/stories/big-numbers.story"),
            1728.0,
            1117.0,
        ),
        (
            include_str!("../../../game_table/stories/big-numbers-phone.story"),
            393.0,
            852.0,
        ),
    ] {
        let update = replay_update(source);
        let mut show = badged(
            Show::new(Table::new(crate::test_data::data(), window(width, height))),
            &update,
        );
        let mut scratch = empty_frame();
        let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
        assert_badges(&drawn, &show, &[(1, "123K/654K"), (2, "123K"), (3, "123K")]);
        // Each card's plaque must stay within the card's horizontal bounds rather than sticking
        // past its left edge.
        let camera = show.table().camera();
        let card = AnchorBox::around(drawn.corners(ElementId(1)).expect("Serra Angel is drawn"));
        let plaque = drawn.draws[..drawn.layer as usize]
            .iter()
            .filter(|draw| draw.material == Material::Panel as u8)
            .map(|draw| {
                AnchorBox::around(outline_corners(
                    draw.model,
                    [0.5, 0.5],
                    drawn.view_projection,
                    camera.window.size,
                ))
            })
            .find(|panel| (panel.centre - card.centre).abs().cmple(card.half).all())
            .expect("Serra Angel has a plaque");
        assert!(
            plaque.centre.x - plaque.half.x >= card.centre.x - card.half.x - 0.5,
            "plaque extends past the card's left edge: plaque={plaque:?}, card={card:?}"
        );
        assert!(
            plaque.centre.x + plaque.half.x <= card.centre.x + card.half.x + 0.5,
            "plaque extends past the card's right edge: plaque={plaque:?}, card={card:?}"
        );
    }

    // A creature with a large signed power/toughness and a large counter disc needs more than the
    // per-card badge record budget and borrows the overflow from the frame's shared text pool.
    let mut update = replay_update(include_str!(
        "../../../game_table/stories/big-numbers.story"
    ));
    let angel = update
        .view
        .objects
        .iter_mut()
        .find(|o| o.slot == ObjectId(1))
        .expect("Serra Angel");
    angel.pt.as_mut().expect("creature pt").power = -123_456;
    angel.counters.push(vellum_protocol::protocol::CounterView {
        kind: vellum_protocol::protocol::Counter::PlusOne,
        count: 123_456,
    });
    let mut show = badged(
        Show::new(Table::new(crate::test_data::data(), window(1728.0, 1117.0))),
        &update,
    );
    let mut scratch = empty_frame();
    let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
    assert_badges(
        &drawn,
        &show,
        &[(1, "-123K/654K"), (1, "123K"), (2, "123K"), (3, "123K")],
    );
}

#[test]
fn compact_quantities_render_on_piles_stack_and_stats() {
    for (source, width, height) in [
        (
            include_str!("../../../game_table/stories/big-quantities.story"),
            1728.0,
            1117.0,
        ),
        (
            include_str!("../../../game_table/stories/big-quantities-phone.story"),
            393.0,
            852.0,
        ),
    ] {
        let update = replay_update(source);
        let mut show = badged(
            Show::new(Table::new(crate::test_data::data(), window(width, height))),
            &update,
        );
        let mut scratch = empty_frame();
        let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
        assert_eq!(show.counts().stack, 1_000_000);
        assert_eq!(show.counts().stack_items, 1);
        let ability_id = kit_frame::frame::ABILITY_IDS + 1;
        assert_badges(
            &drawn,
            &show,
            &[
                (1, "1/1"),
                (1, "×1M"),
                (2, "1M/1M"),
                (2, "1M"),
                (ability_id, "×1M"),
            ],
        );
    }
}

// The generic checks see the card as one element. Only the drawn glyphs tell us
// whether its devotion count has been confused with its modified toughness.
#[test]
fn devotion_and_modified_toughness_have_distinct_badges() {
    use vellum_protocol::protocol::{CardType, PowerToughness, Side, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    let mut view = ViewBuilder::new();
    let permanent = view.card(
        ZoneName::Battlefield,
        Side::YOU,
        "Daxos, Blessed by the Sun",
    );
    permanent.types = vec![CardType::Creature];
    permanent.devotion = Some(3);
    permanent.pt = Some(PowerToughness {
        power: 2,
        toughness: 4,
    });
    for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
        let mut show = badged(
            Show::new(Table::new(crate::test_data::data(), window(width, height))),
            &view.update(),
        );
        let mut scratch = empty_frame();
        let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
        assert_badges(&drawn, &show, &[(0, "2/4"), (0, "3")]);
    }
}

// Only the drawn glyphs tell the station plate's count, 0 included, from a counter's disc.
#[test]
fn a_station_plate_counts_the_charge_counters_and_no_disc_does() {
    use vellum_protocol::protocol::{Counter, CounterView, Side, StationView, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    for (count, plate) in [(0, "0"), (5, "5"), (12, "12")] {
        let mut view = ViewBuilder::new();
        let ship = view.card(ZoneName::Battlefield, Side::YOU, "Warmaker Gunship");
        ship.station = StationView::of(count, [6]);
        ship.counters = vec![CounterView {
            kind: Counter::Charge,
            count: i64::try_from(count).unwrap(),
        }];
        for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
            let mut show = badged(
                Show::new(Table::new(crate::test_data::data(), window(width, height))),
                &view.update(),
            );
            let mut scratch = empty_frame();
            let drawn = frame(&mut show, &mut scratch, 1_000 * MS);
            assert_badges(&drawn, &show, &[(0, plate)]);
        }
    }
}

/// Gained and lost abilities each wear a tile, clear of the plaque and of each other, however
/// many there are. The generic checks see the card as one element and would miss an overlap.
#[test]
fn gained_and_lost_abilities_wear_tiles_clear_of_the_plaque() {
    use kit_ui::widgets::icons::AbilityIcon;
    use vellum_protocol::protocol::{
        AbilityChange, CardType, MarkedAbility, PowerToughness, Side, ZoneName,
    };
    use vellum_protocol::testing::ViewBuilder;

    let change = |ability, lost| AbilityChange { ability, lost };
    let mut view = ViewBuilder::new();
    let permanent = view.card(ZoneName::Battlefield, Side::YOU, "Wetland Sambar");
    permanent.types = vec![CardType::Creature];
    permanent.pt = Some(PowerToughness {
        power: 2,
        toughness: 1,
    });
    permanent.ability_changes = vec![
        change(MarkedAbility::Hexproof, false),
        change(MarkedAbility::Indestructible, false),
        change(MarkedAbility::CantBlock, false),
        change(MarkedAbility::Flying, true),
    ];
    let drawn = [
        AbilityIcon::Hexproof,
        AbilityIcon::Indestructible,
        AbilityIcon::CantBlock,
        AbilityIcon::Flying,
        AbilityIcon::Lost,
    ];
    let cells: Vec<IconCell> = (1..)
        .zip(drawn)
        .map(|(x, ability)| IconCell {
            icon: ability.id(),
            size: LOCK_SIDE,
            rect: [x * 48, 0, 48, 48],
            shadow: 0,
        })
        .collect();
    for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
        let mut show = badged(
            Show::new(Table::new(crate::test_data::data(), window(width, height))),
            &view.update(),
        );
        show.badges_mut().add_icons(3, &cells);
        let mut scratch = empty_frame();
        let frame = frame(&mut show, &mut scratch, 1_000 * MS);
        assert_badges(
            &frame,
            &show,
            &[(0, "2/1"), (0, ""), (0, ""), (0, ""), (0, "")],
        );
        let icons: Vec<u16> = table_records(&frame, Material::Icon)
            .into_iter()
            .map(|(x, _)| x)
            .collect();
        for (nth, ability) in (1..).zip(drawn) {
            let count = icons.iter().filter(|&&x| x == nth * 48).count();
            assert_eq!(count, 1, "{ability:?} is drawn once");
        }
    }
}

/// Every token wears a coin in its bottom left corner, drawn over anything there. Its ability
/// tiles start to the right of where another permanent's do, so the coin does not hide them.
#[test]
fn a_tokens_ability_tiles_start_after_its_coin() {
    use kit_ui::widgets::icons::AbilityIcon;
    use vellum_protocol::protocol::{AbilityChange, MarkedAbility, Side, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    let cells = [IconCell {
        icon: AbilityIcon::CantBlock.id(),
        size: LOCK_SIDE,
        rect: [48, 0, 48, 48],
        shadow: 0,
    }];
    for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
        let tile_at = |token| {
            let mut view = ViewBuilder::new();
            let zombie = view.card(ZoneName::Battlefield, Side::YOU, "Wetland Sambar");
            zombie.token = token;
            zombie.ability_changes = vec![AbilityChange {
                ability: MarkedAbility::CantBlock,
                lost: false,
            }];
            let mut show = badged(
                Show::new(Table::new(crate::test_data::data(), window(width, height))),
                &view.update(),
            );
            show.badges_mut().add_icons(3, &cells);
            let mut scratch = empty_frame();
            let frame = frame(&mut show, &mut scratch, 1_000 * MS);
            table_records(&frame, Material::Icon)[0].1.x
        };
        assert!(tile_at(true) > tile_at(false), "{width}x{height}");
    }
}

/// The exhaust tile stands clear of the plaque and of an ability's tile, and says how many
/// abilities are left only from two up. The generic checks see the card as one element.
#[test]
fn unused_exhaust_abilities_wear_a_tile_that_counts_from_two() {
    use kit_ui::widgets::icons::{AbilityIcon, EXHAUST};
    use vellum_protocol::protocol::{
        AbilityChange, CardType, DesignationView, MarkedAbility, PowerToughness, Side, ZoneName,
    };
    use vellum_protocol::testing::ViewBuilder;

    let cells = [EXHAUST, AbilityIcon::Hexproof.id()].map(|icon| IconCell {
        icon,
        size: LOCK_SIDE,
        rect: [if icon == EXHAUST { 48 } else { 96 }, 0, 48, 48],
        shadow: 0,
    });
    for (left, number) in [(1, ""), (3, "3")] {
        let mut view = ViewBuilder::new();
        let permanent = view.card(ZoneName::Battlefield, Side::OPPONENT, "Wetland Sambar");
        permanent.types = vec![CardType::Creature];
        permanent.pt = Some(PowerToughness {
            power: 2,
            toughness: 1,
        });
        permanent.designations = vec![DesignationView::Exhaust { left }];
        permanent.ability_changes = vec![AbilityChange {
            ability: MarkedAbility::Hexproof,
            lost: false,
        }];
        for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
            let mut show = badged(
                Show::new(Table::new(crate::test_data::data(), window(width, height))),
                &view.update(),
            );
            show.badges_mut().add_icons(3, &cells);
            let mut scratch = empty_frame();
            let frame = frame(&mut show, &mut scratch, 1_000 * MS);
            assert_badges(&frame, &show, &[(0, "2/1"), (0, number), (0, "")]);
            let icons = table_records(&frame, Material::Icon);
            let place = |cell| {
                let icon = icons.iter().find(|&&(x, _)| x == cell);
                icon.expect("the tile has its icon").1
            };
            // The wider tile leaves the other no room beside the plaque, so it goes above.
            let (exhaust, hexproof) = (place(48), place(96));
            if number.is_empty() {
                assert!(exhaust.x < hexproof.x, "the exhaust tile is the first");
            } else {
                assert!(exhaust.y < hexproof.y, "the exhaust tile is the first");
            }
        }
    }
}

/// A card that counts a party wears the badge with its size: beside the plaque of a permanent,
/// and at the top left of a card in hand. The generic checks see the card as one element.
#[test]
fn a_card_that_counts_a_party_wears_its_size() {
    use kit_ui::widgets::icons::PARTY;
    use vellum_protocol::protocol::{CardType, PartyView, PowerToughness, Side, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    let cell = IconCell {
        icon: PARTY,
        size: LOCK_SIDE,
        rect: [48, 0, 48, 48],
        shadow: 0,
    };
    for zone in [ZoneName::Battlefield, ZoneName::Hand] {
        let mut view = ViewBuilder::new();
        let card = view.card(zone, Side::YOU, "Wetland Sambar");
        card.party = Some(PartyView {
            size: 3,
            openings: vec!["Cleric".to_owned()],
        });
        let permanent = zone == ZoneName::Battlefield;
        if permanent {
            card.types = vec![CardType::Creature];
            card.pt = Some(PowerToughness {
                power: 2,
                toughness: 1,
            });
        }
        for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
            let mut show = badged(
                Show::new(Table::new(crate::test_data::data(), window(width, height))),
                &view.update(),
            );
            show.badges_mut().add_icons(3, &[cell]);
            let mut scratch = empty_frame();
            let frame = frame(&mut show, &mut scratch, 1_000 * MS);
            if permanent {
                assert_badges(&frame, &show, &[(0, "2/1"), (0, "3")]);
            } else {
                assert_badges(&frame, &show, &[(0, "3")]);
            }
            let icons = table_records(&frame, Material::Icon);
            assert!(icons.iter().any(|&(x, _)| x == 48), "{zone:?} {width}");
        }
    }
}

/// A Case's lamp is dark until the Case is solved, on an enchantment and beside the plaque of a
/// Case that became a creature. The generic checks see the card as one element.
#[test]
fn a_case_wears_a_lamp_that_lights_once_it_is_solved() {
    use kit_base::tokens::{badge, color};
    use kit_ui::widgets::icons::LAMP;
    use vellum_protocol::protocol::{CardType, DesignationView, PowerToughness, Side, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    let cell = IconCell {
        icon: LAMP,
        size: LOCK_SIDE,
        rect: [48, 0, 48, 48],
        shadow: 0,
    };
    for (designation, ink) in [
        (None, None),
        (
            Some(DesignationView::Unsolved),
            Some(color::WAY_DISABLED_INK),
        ),
        (Some(DesignationView::Solved), Some(badge::PLAQUE_INK)),
    ] {
        for creature in [false, true] {
            let mut view = ViewBuilder::new();
            let case = view.card(ZoneName::Battlefield, Side::OPPONENT, "Case");
            case.types = vec![CardType::Enchantment];
            case.designations = designation.into_iter().collect();
            if creature {
                case.types.push(CardType::Creature);
                case.pt = Some(PowerToughness {
                    power: 3,
                    toughness: 3,
                });
            }
            for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
                let mut show = badged(
                    Show::new(Table::new(crate::test_data::data(), window(width, height))),
                    &view.update(),
                );
                show.badges_mut().add_icons(3, &[cell]);
                let mut scratch = empty_frame();
                let frame = frame(&mut show, &mut scratch, 1_000 * MS);
                let lamp = (frame.draws[..frame.layer as usize].iter())
                    .find(|draw| draw.material == Material::Icon as u8);
                assert_eq!(lamp.map(|draw| draw.tint), ink, "{designation:?}");
                let labels: &[_] = match (ink.is_some(), creature) {
                    (true, true) => &[(0, "3/3"), (0, "")],
                    (true, false) => &[(0, "")],
                    (false, true) => &[(0, "3/3")],
                    (false, false) => &[],
                };
                assert_badges(&frame, &show, labels);
            }
        }
    }
}

/// A prepared creature says so at its foot and turns two outlines round it, for either player and
/// in both layouts, until it is unprepared. The generic checks see the card as one element.
#[test]
fn a_prepared_creature_is_marked_until_it_is_unprepared() {
    use kit_base::tokens::color;
    use vellum_protocol::protocol::{CardType, DesignationView, PowerToughness, Side, ZoneName};
    use vellum_protocol::testing::ViewBuilder;

    for side in [Side::YOU, Side::OPPONENT] {
        for prepared in [true, false] {
            let mut view = ViewBuilder::new();
            let creature = view.card(ZoneName::Battlefield, side, "Adventurous Eater");
            creature.types = vec![CardType::Creature];
            creature.pt = Some(PowerToughness {
                power: 3,
                toughness: 2,
            });
            creature.designations = prepared
                .then_some(DesignationView::Prepared)
                .into_iter()
                .collect();
            for (width, height) in [(1728.0, 1117.0), (393.0, 852.0)] {
                let mut show = badged(
                    Show::new(Table::new(crate::test_data::data(), window(width, height))),
                    &view.update(),
                );
                let mut scratch = empty_frame();
                let frame = frame(&mut show, &mut scratch, 1_000 * MS);
                let labels: &[_] = if prepared {
                    // The label is in the copy label's style, whose glyphs this atlas lacks.
                    &[(0, "3/2"), (0, "")]
                } else {
                    &[(0, "3/2")]
                };
                assert_badges(&frame, &show, labels);
                let rims = (frame.draws.iter())
                    .filter(|draw| draw.tint[..3] == color::PREPARED[..3])
                    .count();
                // The outer rim has the tint itself; the inner one is paler.
                assert_eq!(rims, usize::from(prepared), "{side:?} {width}x{height}");
            }
        }
    }
}
