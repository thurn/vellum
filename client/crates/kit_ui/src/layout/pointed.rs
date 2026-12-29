//! What the pointer is over and holding, as the widgets draw it, and the sliders it drags
//! (docs/vellum-3d.md, "Elements"). `Client::point` tells the layer which element a press under
//! the pointer would reach and which one a press went down on, and asks it for the slider under
//! the pointer and, while that slider is dragged, its box.

use glam::Vec2;

use super::{Layer, Node};
use crate::element::{Action, Anchor};
use crate::input::Rect;
use crate::scroll::Viewport;
use kit_base::geometry::plane::Zoom;
use kit_frame::frame::picking::Area;
use kit_frame::frame::{ElementId, Role, ScreenClip};

/// A live screen node and the input affordances of its containing branch.
pub struct PointerTarget {
    pub id: ElementId,
    pub role: Role,
    pub press: Option<(Action, bool)>,
    pub shown: Option<ElementId>,
    pub focus: bool,
    pub slider: Option<Rect>,
    pub scroller: Option<(ElementId, Viewport)>,
    pub menu: bool,
    pub tooltip: Option<ElementId>,
}

#[derive(Clone, Copy, Default)]
struct Branch {
    scroller: Option<(ElementId, Viewport)>,
    menu: bool,
    passes: bool,
    control: bool,
}

/// A child-first walk of the live input nodes in reverse paint order, offering each to `offer`
/// with the area a press must land in and its branch. `offer` says when it has every answer it
/// needs, which ends the walk.
struct Pick<'a, 'offer> {
    layer: &'a Layer,
    open: bool,
    wheel: Option<(Vec2, f32)>,
    point: Option<Vec2>,
    offer: &'offer mut dyn FnMut(Area, (&'a Node, Rect, Branch)) -> bool,
}

impl<'a> Pick<'a, '_> {
    /// Offers the nodes under `node` and then `node` itself. Returns whether the walk is done.
    fn visit(
        &mut self,
        node: &'a Node,
        (origin, zoom): (Vec2, Zoom),
        clip: Option<ScreenClip>,
        branch: Branch,
        children: impl Iterator<Item = &'a Node>,
    ) -> bool {
        if !node.accepts_input(self.open) {
            return false;
        }
        let held = self.layer.pressed == Some(node.id);
        let geometry = self.layer.geometry(node, origin, zoom, held);
        let masked = geometry.mask(node.mask(), clip);
        let rect = geometry.painted;
        let area = Area::Rect(rect, masked.or(clip).map(|clip| clip.bounds));
        let hit = self.point.is_none_or(|point| area.contains(point));
        // An anchored or overflowing child can take input outside its parent's box.
        if !hit && node.children.is_empty() {
            return false;
        }
        let zoom = geometry.zoom;
        let viewport = node.viewport().filter(|viewport| {
            self.wheel
                .is_none_or(|(delta, notch)| viewport.takes_wheel(delta, notch))
        });
        let ancestor_control = branch.control;
        let branch = Branch {
            control: ancestor_control || node.element.press.is_some() || node.element.focus,
            scroller: viewport
                .map(|viewport| (node.id, viewport))
                .or(branch.scroller),
            menu: branch.menu
                || matches!(
                    node.element.anchor,
                    Some(Anchor::Menu(_) | Anchor::Submenu | Anchor::Dropdown)
                ),
            passes: branch.passes || node.element.style.passes,
        };
        if !node.children.is_empty() {
            let inside_clip = geometry.inside_clip(node, masked, clip);
            let inside = geometry.inside(node);
            for child in children {
                let done = match child.element.anchor {
                    Some(_) => child.corner().is_some_and(|corner| {
                        self.node(
                            child,
                            (corner, zoom),
                            None,
                            Branch {
                                scroller: None,
                                ..branch
                            },
                        )
                    }),
                    None => self.node(child, (inside, zoom), inside_clip, branch),
                };
                if done {
                    return true;
                }
            }
        }
        hit && (self.offer)(
            area,
            (
                node,
                rect,
                Branch {
                    control: ancestor_control,
                    ..branch
                },
            ),
        )
    }

    fn node(
        &mut self,
        node: &'a Node,
        space: (Vec2, Zoom),
        clip: Option<ScreenClip>,
        branch: Branch,
    ) -> bool {
        self.visit(node, space, clip, branch, node.children.iter().rev())
    }
}

impl Layer {
    /// Takes `hovered`, the element a press under the pointer would reach, and `pressed`, the
    /// element a press that has not ended went down on, which the next frame draws so and
    /// marks `HOVERED` and `HELD`.
    pub fn point_at(&mut self, hovered: Option<ElementId>, pressed: Option<ElementId>) {
        if self.hovered != hovered {
            for (target, over) in [(self.hovered, false), (hovered, true)] {
                if let Some(node) = target.and_then(|id| self.screen.as_mut()?.find_mut(id)) {
                    node.set_hovering(over, self.reduce_motion);
                    for child in &mut node.children {
                        child.set_hovering(over, self.reduce_motion);
                    }
                }
            }
            self.hovered = hovered;
        }
        self.pressed = pressed;
    }

    /// The first value `want` gives for an element at `point`, asking the innermost first:
    /// the floats drawn over the screen, the last drawn first, then the screen, without what
    /// waits for the table to settle (`Element::waits`) unless the layer is `open`, then the
    /// floats drawn under it. A visible modal overlay owns the input. An element is at
    /// `point` where it is drawn: moved by its own transition and by the scroll of the elements
    /// it is in, and inside the box of every element it is in that clips or scrolls. As in CSS,
    /// a child that overflows a box that does neither is drawn outside it, and takes presses
    /// there; `write` marks the same elements interactive.
    pub(super) fn hit<T>(
        &self,
        point: glam::Vec2,
        open: bool,
        want: impl Fn(&Node, Rect) -> Option<T>,
    ) -> Option<T> {
        self.pick(point, open, None, |node, rect, _| want(node, rect))
    }

    /// Picks the frontmost live input node once. Scroll and menu information follows the
    /// winning node's ancestry, so an overlapping sibling cannot claim the same event.
    #[must_use]
    pub fn pointer_target(
        &self,
        point: Vec2,
        open: bool,
        wheel: Option<(Vec2, f32)>,
    ) -> Option<PointerTarget> {
        let menu_only = self.menu_only(open);
        self.pick(point, open, wheel, |node, rect, branch| {
            self.pointer_target_of(menu_only, node, rect, branch)
        })
    }

    /// The id of `pointer_target` without a wheel at each of `points`, from one walk of the
    /// nodes instead of one per point. Which node takes a point never depends on the other
    /// points, and a node is offered to every point still without one. The pointer-route
    /// interface check asks this of the centre of every control in each frame it judges.
    #[must_use]
    pub fn pointer_target_ids(&self, points: &[Vec2], open: bool) -> Vec<Option<ElementId>> {
        let menu_only = self.menu_only(open);
        let mut found = vec![None; points.len()];
        if points.is_empty() {
            return found;
        }
        let mut remaining: Vec<(usize, Vec2)> = points.iter().copied().enumerate().collect();
        self.walk(open, None, None, &mut |area, (node, _, branch)| {
            // What the node gives a press does not depend on where in it the press lands.
            let mut target: Option<Option<ElementId>> = None;
            let mut i = 0;
            while i < remaining.len() {
                let (slot, point) = remaining[i];
                if !area.contains(point) {
                    i += 1;
                    continue;
                }
                let id = *target
                    .get_or_insert_with(|| self.pointer_target_id_of(menu_only, node, branch));
                if id.is_some() {
                    found[slot] = id;
                    remaining.swap_remove(i);
                } else {
                    break;
                }
            }
            remaining.is_empty()
        });
        found
    }

    /// The id `pointer_target_of` would return for `node`, skipping `Element::press` clones and
    /// deferring `tooltip_of` until every cheaper input check fails.
    fn pointer_target_id_of(
        &self,
        menu_only: bool,
        node: &Node,
        branch: Branch,
    ) -> Option<ElementId> {
        if menu_only && !branch.menu {
            return None;
        }
        let element = &node.element;
        let menu = matches!(
            element.anchor,
            Some(Anchor::Menu(_) | Anchor::Submenu | Anchor::Dropdown)
        );
        let scrolls = branch.scroller.is_some_and(|(id, _)| id == node.id);
        let shown = element.show.is_some();
        let panel = !branch.passes
            && !branch.control
            && (element.role == Role::Player
                || element.style.background.is_some_and(|color| color[3] > 0)
                || !element.style.backdrop_filter.is_empty());
        let takes_input = element.press.is_some()
            || element.focus
            || scrolls
            || menu
            || panel
            || shown
            || self.tooltip_of(&element.name, element.role).is_some();
        takes_input.then_some(node.id)
    }

    /// Whether context menus and dropdown lists own presses within their bounds, including
    /// over HUD floats and over the rows after their field. The pick asks the last row first,
    /// so without this the row under an open list's lower items would take them. Inside a
    /// modal, such as the Settings sheet over a game, a list in the modal owns them in the
    /// same way.
    fn menu_only(&self, open: bool) -> bool {
        open && self.menu_open_in_input(open)
    }

    /// What `node`, painted at `rect` in `branch`, gives a press that lands on it, or `None`
    /// when the press goes on to the nodes painted under it.
    fn pointer_target_of(
        &self,
        menu_only: bool,
        node: &Node,
        rect: Rect,
        branch: Branch,
    ) -> Option<PointerTarget> {
        if menu_only && !branch.menu {
            return None;
        }
        let element = &node.element;
        let tooltip = self.tooltip_of(&element.name, element.role);
        let menu = matches!(
            element.anchor,
            Some(Anchor::Menu(_) | Anchor::Submenu | Anchor::Dropdown)
        );
        let takes_input = element.press.is_some() || element.focus || tooltip.is_some();
        let scrolls = branch.scroller.is_some_and(|(id, _)| id == node.id);
        let shown = element.show.map(kit_frame::frame::Show::object_id);
        let panel = !branch.passes
            && !branch.control
            && (element.role == Role::Player
                || element.style.background.is_some_and(|color| color[3] > 0)
                || !element.style.backdrop_filter.is_empty());
        if !(takes_input || scrolls || menu || panel || shown.is_some()) {
            return None;
        }
        Some(PointerTarget {
            id: node.id,
            role: element.role,
            press: element.press.clone().map(|press| (press, element.enabled)),
            shown,
            focus: element.focus,
            slider: (element.enabled && element.role == Role::Slider).then_some(rect),
            scroller: branch.scroller,
            menu: branch.menu,
            tooltip,
        })
    }

    /// Whether an overlay owns the space outside its controls too.
    #[must_use]
    pub fn pointer_modal(&self, open: bool) -> bool {
        self.input_modal(open).is_some()
    }

    /// The first value `want` gives for a node whose area holds `point`, in the order `walk`
    /// offers them.
    fn pick<T>(
        &self,
        point: Vec2,
        open: bool,
        wheel: Option<(Vec2, f32)>,
        want: impl Fn(&Node, Rect, Branch) -> Option<T>,
    ) -> Option<T> {
        let mut found = None;
        self.walk(open, wheel, Some(point), &mut |_, (node, rect, branch)| {
            found = want(node, rect, branch);
            found.is_some()
        });
        found
    }

    /// Offers the live input nodes to `offer` in the order a press finds them (`hit`): the
    /// modal overlay's alone when one owns the input; otherwise the screen's children drawn
    /// above the floats, the floats drawn over the screen, the rest of the screen, and the
    /// floats drawn under it. With `point`, offers only nodes whose area holds it. Stops once
    /// `offer` returns true.
    fn walk<'a>(
        &'a self,
        open: bool,
        wheel: Option<(Vec2, f32)>,
        point: Option<Vec2>,
        offer: &mut dyn FnMut(Area, (&'a Node, Rect, Branch)) -> bool,
    ) {
        let mut pick = Pick {
            layer: self,
            open,
            wheel,
            point,
            offer,
        };
        let branch = Branch::default();
        if let Some(modal) = self.input_modal(open) {
            let point = match modal.element.anchor {
                Some(_) => modal.corner(),
                None => Some(Vec2::ZERO),
            };
            if let Some(point) = point {
                pick.node(modal, (point, Zoom::IDENTITY), None, branch);
            }
            return;
        }
        let floats = |pick: &mut Pick<'a, '_>, under: bool| {
            (self.floats.iter().rev())
                .filter(|float| float.id.under_screen() == under)
                .any(|float| {
                    float.corner().is_some_and(|corner| {
                        let rect = float.node.rect;
                        let pivot = corner + Vec2::new(rect.width, rect.height) / 2.0;
                        let zoom = Zoom::around(pivot, float.look.scale);
                        pick.node(&float.node, (corner, zoom), None, branch)
                    })
                })
        };
        let over_floats = self
            .screen
            .iter()
            .flat_map(|node| node.children.iter().rev())
            .filter(|child| super::write::above_floats(child))
            .any(|child| {
                let corner = match child.element.anchor {
                    Some(_) => child.corner(),
                    None => Some(Vec2::ZERO),
                };
                corner
                    .is_some_and(|corner| pick.node(child, (corner, Zoom::IDENTITY), None, branch))
            });
        if over_floats || floats(&mut pick, false) {
            return;
        }
        let screen = self.screen.as_ref().is_some_and(|node| {
            let corner = match node.element.anchor {
                Some(_) => node.corner(),
                None => Some(Vec2::ZERO),
            };
            corner.is_some_and(|corner| {
                let children = node
                    .children
                    .iter()
                    .rev()
                    .filter(|child| !super::write::above_floats(child));
                pick.visit(node, (corner, Zoom::IDENTITY), None, branch, children)
            })
        });
        if !screen {
            floats(&mut pick, true);
        }
    }

    /// The enabled slider at `point`, leaving out what waits for the table unless the layer is `open`: its id, its press and its box
    /// on the window.
    #[must_use]
    pub fn slider_at(&self, point: Vec2, open: bool) -> Option<(ElementId, Action, Rect)> {
        self.hit(point, open, |node, rect| {
            slider(node).map(|press| (node.id, press, rect))
        })
    }

    /// Menu sliders have a larger thumb and arbitrate touch drags with the body.
    #[must_use]
    pub fn card_slider(&self, id: ElementId) -> bool {
        self.find(id).is_some_and(|node| {
            node.element.role == Role::Slider
                && node.element.style.surface == Some(kit_base::paint::MenuSurface::Field)
        })
    }

    /// The press and the box on the window of the enabled slider `id`, if the screen shows it.
    #[must_use]
    pub fn slider(&self, id: ElementId) -> Option<(Action, Rect)> {
        let (node, rect) = self.positioned_node(id, true)?;
        slider(node).map(|press| (press, rect))
    }

    /// The live box of an active screen node, independent of its paint order.
    pub(super) fn positioned_node(&self, id: ElementId, open: bool) -> Option<(&Node, Rect)> {
        fn search<'a>(
            layer: &Layer,
            node: &'a Node,
            id: ElementId,
            open: bool,
            origin: Vec2,
            zoom: Zoom,
        ) -> Option<(&'a Node, Rect)> {
            if !node.accepts_input(open) {
                return None;
            }
            let geometry = layer.geometry(node, origin, zoom, layer.pressed == Some(node.id));
            if node.id == id {
                return Some((node, geometry.painted));
            }
            let inside = geometry.inside(node);
            node.children.iter().find_map(|child| {
                let origin = match child.element.anchor {
                    Some(_) => child.corner()?,
                    None => inside,
                };
                search(layer, child, id, open, origin, geometry.zoom)
            })
        }
        let screen = self.screen.as_ref()?;
        let origin = match screen.element.anchor {
            Some(_) => screen.corner()?,
            None => Vec2::ZERO,
        };
        search(self, screen, id, open, origin, Zoom::IDENTITY)
    }

    /// The press of the focused element, if it is an enabled slider.
    #[must_use]
    pub fn focused_slider(&self, open: bool) -> Option<Action> {
        self.focused_node(open).and_then(slider)
    }
}

/// The press of `node` if it is an enabled slider.
fn slider(node: &Node) -> Option<Action> {
    let element = &node.element;
    (element.role == Role::Slider && element.enabled)
        .then(|| element.press.clone())
        .flatten()
}
