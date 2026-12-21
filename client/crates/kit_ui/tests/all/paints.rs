use glam::Affine3A;
use kit_base::geometry::{Window, plane::ScreenPlane};
use kit_frame::frame::{Frame, FrameBuilder, Material, RADIAL};
use kit_ui::element::{BackgroundBox, Border, Extent, Gradient, Length, Stop, holder, row};
use kit_ui::input::Tier;
use kit_ui::layout::Layer;

#[test]
fn a_padding_box_gradient_leaves_the_border_box_gradient_visible() {
    let gold = [255, 195, 63, 255];
    let stone = [53, 50, 48, 255];
    let fill = Gradient::linear(180.0, &[Stop::new(stone)]);
    let rim = Gradient::radial(
        false,
        Extent::FarthestCorner,
        (Length::Percent(50.0), Length::Percent(50.0)),
        &[Stop::new(gold)],
    );
    let panel = row()
        .width(100.0)
        .height(50.0)
        .radius(10.0)
        .border(Border::uniform([0; 4], 4.0))
        .background_image(vec![fill, rim])
        .background_boxes(vec![BackgroundBox::Padding, BackgroundBox::Border]);
    let mut layer = Layer::new();
    layer.show(Some(holder().child(panel)));

    let plane = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
    let mut frame = Frame::with_capacity(4, 4, 16);
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    layer.write(&mut builder, &plane, true);
    let frame = builder.finish();

    let [rim, fill] = frame.draws.as_slice() else {
        panic!("expected two gradient draws, got {}", frame.draws.len());
    };
    for draw in [rim, fill] {
        assert_eq!(draw.material, Material::Gradient as u8);
    }
    assert_ne!(rim.layer & RADIAL, 0);
    assert_eq!(fill.layer & RADIAL, 0);
    for (params, expected) in [
        (rim.params, [100.0, 50.0, 10.0]),
        (fill.params, [92.0, 42.0, 6.0]),
    ] {
        assert!(
            params
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < f32::EPSILON)
        );
    }
}

/// The panel records of a focused text button, drawn with the focus highlight shown or not.
fn focused_button_panels(shown: bool) -> Vec<kit_frame::frame::Draw> {
    let mut layer = Layer::new();
    layer.show(Some(holder().child(
        kit_ui::widgets::button("Save").on_press("save".to_owned()),
    )));
    layer.move_focus(true, true);
    assert!(layer.focused().is_some(), "Tab focuses the button");
    layer.show_focus(shown);
    let plane = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
    let mut frame = Frame::with_capacity(4, 4, 16);
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    layer.write(&mut builder, &plane, true);
    let frame = builder.finish();
    (frame.draws.iter())
        .filter(|draw| draw.material == Material::Panel as u8)
        .copied()
        .collect()
}

#[test]
fn a_focused_text_button_wears_a_ring_only_while_the_focus_highlight_shows() {
    let rim = kit_base::tokens::color::AMETHYST_HEADING.map(u16::from);
    let ringed = |draw: &kit_frame::frame::Draw| {
        draw.uv == rim && draw.params[3] >= kit_base::tokens::size::BORDER
    };
    assert!(
        focused_button_panels(true).iter().any(ringed),
        "the focused button's panel has a lavender rim at the border width"
    );
    assert!(
        !focused_button_panels(false).iter().any(ringed),
        "a pointer player sees no ring"
    );
}

#[test]
fn a_ghost_button_draws_no_panel_at_rest_and_lights_on_hover_or_focus() {
    use kit_base::paint::MenuSurface;
    use kit_ui::widgets::{ButtonStyle, ButtonTone, ButtonWidth, button_styled};

    let write_panels = |layer: &mut Layer| {
        let plane = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
        let mut frame = Frame::with_capacity(4, 4, 16);
        let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
        layer.write(&mut builder, &plane, true);
        let frame = builder.finish();
        let panels: Vec<_> = frame
            .draws
            .iter()
            .filter(|draw| draw.material == Material::Panel as u8)
            .copied()
            .collect();
        let gradients = frame
            .draws
            .iter()
            .filter(|draw| draw.material == Material::Gradient as u8)
            .count();
        let id = frame
            .resolved
            .iter()
            .find(|node| frame.name(node.name) == "Reset")
            .expect("ghost button resolved")
            .id;
        (id, panels, gradients)
    };

    let mut layer = Layer::new();
    layer.show(Some(
        holder().child(
            button_styled(
                "Reset",
                ButtonStyle::compact(ButtonTone::Ghost, ButtonWidth::Intrinsic),
            )
            .surface(MenuSurface::Button)
            .on_press("reset".to_owned()),
        ),
    ));

    let (id, rest_panels, rest_gradients) = write_panels(&mut layer);
    assert!(rest_panels.is_empty(), "ghost button has no box at rest");
    assert_eq!(rest_gradients, 0, "ghost button has no gradient at rest");

    layer.point_at(Some(id), None);
    let (_, hovered_panels, _) = write_panels(&mut layer);
    assert!(
        !hovered_panels.is_empty(),
        "ghost button paints a hover surface under the pointer"
    );

    layer.point_at(None, None);
    layer.move_focus(true, true);
    layer.show_focus(true);
    let (_, focused_panels, _) = write_panels(&mut layer);
    let rim = kit_base::tokens::color::AMETHYST_HEADING.map(u16::from);
    assert!(
        focused_panels
            .iter()
            .any(|draw| draw.uv == rim && draw.params[3] >= kit_base::tokens::size::BORDER),
        "ghost button wears the focus ring when focused"
    );
}
