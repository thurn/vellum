//! A fan that scrolls sideways, as Arena's search browser holds up cards: the cards
//! scrolled past an end stack at that end instead of being cut off by the viewport's edge, and
//! every card a press may reach shows a press square.

use glam::Vec2;
use kit_base::geometry::Rect;
use kit_space::arrange::screen::{FanShape, ScreenFit, ScreenItem, ScreenView};
use kit_space::arrange::upright_press_square;

/// The desktop tray's space and card sizes, in stage pixels of a stage 900 tall.
fn browser(count: usize) -> (ScreenView, Rect, f32) {
    let fit = ScreenFit {
        aspect: 1.4,
        most: 200.0,
        least: 104.0,
        gap: 14.0,
        press: 44.0,
        target: 44.0,
    };
    let region = Rect {
        x: 332.0,
        y: 152.0,
        width: 936.0,
        height: 420.0,
    };
    let shape = FanShape {
        step: 0.42,
        drop: 0.08,
        turn: 8.0,
        peek: 0.08,
        stacked: 3,
        least: 1.0,
    };
    let view = fit.scrolling_fan(count, region, shape).view(1.0);
    (view, region, fit.press)
}

/// At the start, middle and end of the scroll, every card lies inside the viewport, full size
/// and uncut, and each card a press reaches shows a press square beside the card over it.
#[test]
fn a_long_search_stacks_its_ends_inside_the_viewport() {
    for count in [17, 40] {
        let (mut view, region, press) = browser(count);
        assert!(view.limit() > 0.0, "{count} cards scroll");
        assert_eq!(view.cut(), None, "the fan cuts no card off");
        for offset in [0.0, view.limit() / 2.0, view.limit()] {
            view.scroll_to(offset);
            let shown: Vec<_> = (0..count).map(|i| view.shown(i).expect("shown")).collect();
            for (index, item) in shown.iter().enumerate() {
                let right = item.rect.right();
                assert!(
                    item.rect.x >= region.x && right <= region.right(),
                    "{count} cards at {offset}: card {index} spans {}..{right}, outside the view",
                    item.rect.x
                );
                // A card lies under the next unless that one is tucked under the right stack's top.
                if index + 1 < count && !view.tucked(index) && !view.tucked(index + 1) {
                    let showing = shown[index + 1].rect.x - item.rect.x;
                    assert!(
                        showing >= press - 0.01,
                        "{count} cards at {offset}: card {index} shows {showing} but is pressed"
                    );
                }
            }
        }
        view.scroll_to(0.0);
        assert!(
            !view.tucked(0) && view.tucked(count - 1),
            "the right end stacks"
        );
        view.scroll_to(view.limit());
        assert!(
            view.tucked(0) && !view.tucked(count - 1),
            "the left end stacks"
        );
    }
}

/// The corners of `item`, turned about its middle.
fn corners(item: ScreenItem) -> [Vec2; 4] {
    let half = Vec2::new(item.rect.width, item.rect.height) / 2.0;
    let middle = Vec2::new(item.rect.x, item.rect.y) + half;
    let turn = Vec2::from_angle(item.turn.to_radians());
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| middle + turn.rotate(half * Vec2::new(x, y)))
}

/// A search scrolled so that the first card of the spread stood a press square's width from the
/// left stack's top card left that top card pressable, though the turned card over it covered
/// part of the square. At each place the fan can be scrolled to, a card that is not tucked shows
/// a whole upright square.
#[test]
fn a_card_sliding_into_a_stack_is_tucked_before_it_shows_too_little() {
    let count = 17;
    let (mut view, _, press) = browser(count);
    let everywhere = Rect {
        x: -4000.0,
        y: -4000.0,
        width: 8000.0,
        height: 8000.0,
    };
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred steps"
    )]
    let steps = view.limit().ceil() as u16;
    for step in 0..=steps {
        view.scroll_to(f32::from(step));
        for index in 0..count - 1 {
            // Under the right stack, the card after this one lies beneath it.
            if view.tucked(index) || view.tucked(index + 1) {
                continue;
            }
            let [card, over] = [index, index + 1].map(|at| corners(view.shown(at).expect("shown")));
            assert!(
                upright_press_square(card, everywhere, press, std::iter::once(over)).is_some(),
                "scrolled {step}: card {index} is pressable but shows no press square"
            );
        }
    }
}

/// A search with few cards fits without scrolling: one centred fan with no stack.
#[test]
fn a_short_search_is_one_fan() {
    let (view, region, _) = browser(3);
    assert!(view.limit() <= 0.0, "a short search does not scroll");
    let first = view.shown(0).expect("shown");
    let last = view.shown(2).expect("shown");
    let middle = f32::midpoint(first.rect.x, last.rect.right());
    assert!(
        (middle - (region.x + region.width / 2.0)).abs() < 1.0,
        "centred"
    );
    assert!(!(0..3).any(|index| view.tucked(index)));
}

/// Five cards looked at in a narrow window, whose preferred spacing would scroll, show a press square
/// each instead: at full size, and slightly narrowed in a narrower window.
#[test]
fn a_short_fan_tightens_before_it_hides_a_card() {
    let fit = ScreenFit {
        aspect: 1.4,
        most: 104.0,
        least: 54.0,
        gap: 6.0,
        press: 52.0,
        target: 40.0,
    };
    let shape = FanShape {
        step: 0.42,
        drop: 0.08,
        turn: 8.0,
        peek: 0.08,
        stacked: 3,
        least: 0.75,
    };
    for (width, full) in [(327.0, true), (294.0, false)] {
        let region = Rect {
            x: 8.0,
            y: 96.0,
            width,
            height: 223.0,
        };
        let view = fit.scrolling_fan(5, region, shape).view(1.0);
        assert!(view.limit() <= 0.0, "five cards fit in {width}");
        let shown: Vec<_> = (0..5).map(|i| view.shown(i).expect("shown")).collect();
        assert_eq!(shown[0].rect.width >= fit.most, full, "in {width}");
        for pair in shown.windows(2) {
            assert!(pair[1].rect.x - pair[0].rect.x >= fit.target, "in {width}");
        }
        // More cards than can each show a press square still scroll at full size.
        let long = fit.scrolling_fan(9, region, shape).view(1.0);
        assert!(long.limit() > 0.0, "nine cards scroll in {width}");
    }
}

/// Six places in a narrow window need cards about a third narrower. Narrowing them widens the
/// step between them, so that each shows a press square and none is stacked.
#[test]
fn a_fan_narrowed_by_a_third_shows_every_card() {
    let fit = ScreenFit {
        aspect: 1.4,
        most: 107.0,
        least: 54.0,
        gap: 6.0,
        press: 52.0,
        target: 40.0,
    };
    let shape = FanShape {
        step: 0.52,
        drop: 0.03,
        turn: 4.0,
        peek: 0.08,
        stacked: 3,
        least: 0.65,
    };
    let region = Rect {
        x: 8.0,
        y: 96.0,
        width: 309.0,
        height: 172.0,
    };
    let view = fit.scrolling_fan(6, region, shape).view(1.0);
    assert!(view.limit() <= 0.0, "six cards fit");
    let shown: Vec<_> = (0..6).map(|i| view.shown(i).expect("shown")).collect();
    for pair in shown.windows(2) {
        assert!(pair[1].rect.x - pair[0].rect.x >= fit.target + fit.gap);
    }
}
