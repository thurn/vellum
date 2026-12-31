//! The card groups placement lays out, before fitting them to a window.

use vellum_protocol::protocol::{ObjectView, PlayerView, ZoneName};

use game_table::table::{
    Beneath, Group, MOST_CREATURES_UNPILED, PileRules, TableShape, Zones, grouped, prepare_row,
    zone_members,
};

/// A group of cards laid out together, with held cards and attachments tucked behind it.
pub(super) struct CardGroup<'a> {
    pub(super) pile: Vec<&'a ObjectView>,
    pub(super) held: Vec<&'a ObjectView>,
    pub(super) attachments: Vec<&'a ObjectView>,
}

/// The zones of the view's table shape in `Group::ALL` order, with the placement order of each
/// pile and row.
#[must_use]
pub(super) fn zone_groups(view: &PlayerView) -> Vec<Vec<CardGroup<'_>>> {
    let shape = TableShape::of_view(view);
    let zones = Zones::of_view(view, &[]);
    // The rule under which the fewest rows pile, so a signature tells apart the most.
    let rules = PileRules::of_view(view, MOST_CREATURES_UNPILED);
    // Keep the same signature for ordinary games. When anyone antes or has a card in a
    // junkyard, include every seat's pile of that zone, so changing the owner also changes the signature.
    let antes = view.objects.iter().any(|o| o.zone == ZoneName::Ante);
    let junkyards = (view.players.sides()).any(|(_, player)| !player.junkyard.is_empty());
    let shows = |zone| match zone {
        ZoneName::Ante => antes,
        ZoneName::Junkyard => junkyards,
        ZoneName::AttractionDeck => false,
        _ => true,
    };
    Group::ALL
        .into_iter()
        .zip(zone_members(&zones))
        .filter(|(group, _)| {
            group.in_shape(shape) && !matches!(group, Group::Pile { zone, .. } if !shows(*zone))
        })
        .map(|(group, cards)| {
            let Group::Row { row, .. } = group else {
                return vec![CardGroup {
                    pile: cards,
                    held: Vec::new(),
                    attachments: Vec::new(),
                }];
            };
            let (cards, under, names) = prepare_row(&cards, row, None);
            let beneath = Beneath::new(under, &cards);
            let groups = grouped((&cards, &beneath), (names, None, rules.for_group(group)));
            groups
                .piles()
                .map(|pile| {
                    let host = pile[0].slot;
                    CardGroup {
                        pile: pile.to_vec(),
                        held: beneath.of(host, false).collect(),
                        attachments: beneath.of(host, true).collect(),
                    }
                })
                .collect()
        })
        .collect()
}
