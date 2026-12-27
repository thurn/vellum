//! Craft's materials: one pick from among the permanents the player controls and the cards in
//! their graveyard.
//!
//! [CR 702.167a](https://yawgatog.com/resources/magic-rules/#R702167a): "from among permanents
//! you control and/or cards in your graveyard". Where every material is a card in the
//! graveyard, they are laid out in a browser (`92KeSu_ByBg` 1:12:08). Where a permanent is
//! among them, each is picked where it lies, and the graveyard is outlined and opens its
//! viewer, whose cards are picked like the permanents (`92KeSu_ByBg` 21:33).

use vellum_engine::card::{Measure, Part, Purpose};
use vellum_engine::{Decision, GameTable, Layout, Observation, Opt, State, Zone};
use vellum_messages::Msg;

use super::{ObjectId, Table, ZoneName, object};
use crate::prompt::PromptView;
use crate::prompt::held::options;
use crate::protocol::slots;

/// Whether `d`, the decision open in `shown`, picks craft's materials.
pub(in crate::prompt) fn picks<L: Layout>(
    shown: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
) -> bool {
    d.prompt.purpose == Purpose::ExileCost
        && d.prompt.part == Part::Pick
        && vellum_engine::choosing_materials(shown, t)
}

/// What `d`, the decision open in `shown`, takes where it picks the cards of a graveyard for a
/// cost of as many as the player likes: "one or more creature cards". They are laid out in the
/// browser that craft's materials in a graveyard are, under the same words.
pub(in crate::prompt) fn any_number_of_cards<L: Layout>(
    shown: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
) -> Option<String> {
    if d.prompt.purpose != Purpose::ExileCost
        || d.prompt.part != Part::Pick
        || vellum_engine::choosing_materials(shown, t)
    {
        return None;
    }
    let (_, chosen, words) = vellum_engine::chosen_cost_being_paid(shown, t)?;
    if chosen.zone != Zone::Graveyard || !matches!(chosen.measure, Measure::AtLeast(_)) {
        return None;
    }
    vellum_card_text::render_cost_cards(*chosen, &words)
}

/// Whether the open decision on `table` picks craft's materials.
pub(super) fn asked<L: Layout>(table: &Table<'_, L>) -> bool {
    table.d.is_some_and(|d| picks(table.shown, table.t, d))
}

/// Whether materials among `offered` are picked where they lie: one of them is a permanent.
pub(super) fn lie_in_sight<L: Layout>(table: &Table<'_, L>, offered: &[ObjectId]) -> bool {
    offered.iter().any(|&slot| {
        object(&table.view.objects, slot).is_some_and(|o| o.zone == ZoneName::Battlefield)
    })
}

/// The objects that `d` offers.
fn offered<L: Layout>(d: &Decision<L>) -> impl Iterator<Item = L::Slot> {
    (options(d).into_iter()).filter_map(|option| match option {
        Opt::Object(slot) => Some(slot),
        _ => None,
    })
}

/// The material whose zone says where the whole pick is made: a permanent wherever one is
/// offered, or else a card in the graveyard.
pub(in crate::prompt) fn first<L: Layout>(
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Option<L::Slot> {
    offered(d)
        .find(|&slot| obs.object(slot).zone() == Zone::Battlefield)
        .or_else(|| offered(d).next())
}

/// Words `view`, the prompt of the pick `d` of materials that `what` describes, by the zone it
/// is made in, and names the graveyard's top card where the pile offers some of them, which
/// says what the client outlines ([`PromptView::about`]).
pub(in crate::prompt) fn word<L: Layout>(
    view: &mut PromptView,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    what: Option<&str>,
) {
    let asks = what.map_or_else(Msg::prompt_exile_cost_unnamed, |what| {
        Msg::prompt_exile_cost_title(what)
    });
    if view
        .from
        .is_some_and(|lies| lies.zone == ZoneName::Graveyard)
    {
        view.title = Msg::prompt_choose_option();
        view.subtitle = asks;
        return;
    }
    view.title = asks;
    view.subtitle = Msg::default();
    if offered(d).any(|slot| obs.object(slot).zone() == Zone::Graveyard) {
        view.about = slots(obs.graveyard(d.player).last().copied());
    }
}
