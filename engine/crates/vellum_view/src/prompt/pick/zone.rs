//! Picks of cards from a zone that is not the table: a hand, the top of a library, a library
//! searched, a graveyard. A library's cards and a graveyard's are laid out in a tray; the
//! viewer's own hand is picked where it lies. Manifest dread answers on the first pick.
//! Other prompts have a button to confirm, and one to decline where they may take nothing.
//! A search of cards that lie in two zones, a library and a graveyard, shows one zone at a time
//! behind a tab for each (`tabs.rs`); a search that exiles what it finds, of any zones, lays
//! them all out in one tray.

use std::collections::VecDeque;
use vellum_engine::sorting;

use vellum_engine::card::{Measure, Place, Purpose};
use vellum_engine::filter::Evaluate as _;
use vellum_engine::state::Pending;
use vellum_engine::{Layout, SlotId as _};
use vellum_messages::Msg;

use super::super::open::evidence_needed;
use super::{Objects, Opens, Tabs, card, evidence::Evidence, object};
use crate::prompt::held::{Table, offered};
use crate::prompt::{Lies, ObjectId, PartName};
use crate::protocol::{DecisionView, ObjectView, Side, ZoneName};
use crate::script::Subject;

/// Lay out targets in piles, where the table shows only the top card or no cards.
pub(super) fn target_tray(eligible: &[Subject], objects: &[ObjectView]) -> Vec<ObjectId> {
    eligible
        .iter()
        .filter_map(|&on| {
            let Subject::Object { slot } = on else {
                return None;
            };
            let zone = object(objects, slot)?.zone;
            (!matches!(
                zone,
                ZoneName::Battlefield | ZoneName::Stack | ZoneName::Hand
            ))
            .then_some(slot)
        })
        .collect()
}

impl Objects {
    /// A choice of cards from the zone `decision`'s prompt says they lie in, the open decision
    /// on `table`:
    ///
    /// - a search of a library, of the cards it can find, which may find nothing
    ///   ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b): "that player
    ///   isn't required to find some or all of those cards");
    /// - a look at the top of a library or at a hand that may take one of its cards: asked
    ///   whether, then which, as one prompt that may take nothing;
    /// - cards of the viewer's hand to discard, to put on the bottom after a mulligan
    ///   ([CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)) or to exile for a
    ///   cost, and a discard of one card of a kind in place of several;
    /// - cards of a graveyard to exile for a cost
    ///   ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the
    ///   total cost");
    /// - one of the cards on top of a library, as a manifest dread's
    ///   ([CR 701.62a](https://yawgatog.com/resources/magic-rules/#R70162a): "Look at the top
    ///   two cards of your library. Manifest one of them").
    ///
    /// An optional search or library look starts empty even with a single match.
    /// The cards of an opening hand that can act open picked
    /// all, as Arena's "Opening Hand Actions" says: "You will take all available opening hand
    /// actions unless you deselect them." (`FHDdnadkX70 4:51.5`, `Jid9FrYiQSs 23:25.0`).
    pub(super) fn from_zone<L: Layout>(
        table: &Table<'_, L>,
        purpose: Purpose,
        decision: &DecisionView,
    ) -> Option<Objects> {
        let prompt = &decision.prompt;
        let lies = prompt.from?;
        let offered = offered(decision);
        let cards = shown_cards(table, lies, &offered);
        let in_graveyard = lies.zone == ZoneName::Graveyard;
        let exile_cost = matches!(
            purpose,
            Purpose::ExileCost | Purpose::ExileOtherCost | Purpose::Delve
        );
        let (opens, takes) =
            zone_picks(table, prompt, &cards, &offered, exile_cost && in_graveyard)?;
        let (at_least, ends) = super::limits::ends(table, purpose, decision);
        let all = u16::try_from(takes.len()).unwrap_or(u16::MAX);
        // A cost that asks for card types among the cards takes any number of them.
        let types_need = types_asked(table).filter(|_| exile_cost && in_graveyard);
        let resolving = matches!(table.s.pending(), Pending::Resolving(_));
        let evidence = evidence_needed(table.record, table.shown, table.t, resolving)
            .filter(|_| in_graveyard)
            .map(|need| Evidence::open(table, &cards, need));
        let most = match opens {
            Opens::Instead(_) => table.record.most.min(all),
            _ if types_need.is_some() => all,
            _ => match &evidence {
                Some(evidence) => all.min(evidence.most),
                None => table.record.most.max(1).min(all),
            },
        };
        let searched = searches(table, purpose, lies, &offered);
        let own_hand = lies
            == Lies {
                player: Side::YOU,
                zone: ZoneName::Hand,
            };
        let tray = zone_tray(table, &cards, &takes, own_hand, searched);
        // A search whose cards lie in two zones shows one at a time, behind a tab for each,
        // except one that exiles what it finds: Arena's "Exile" fans the cards of all the zones
        // searched together (`tovCPHl-gOM 40:24.0`).
        let exiles = purpose.is_search() && table.record.places[0] == Place::Exile;
        let tabs = (searched && !exiles)
            .then(|| Tabs::zones(table, &tray))
            .flatten();
        let optional = ends || opens == Opens::Whether;
        let library_look = purpose == Purpose::Look && lies.zone == ZoneName::Library;
        let exiles_own = own_hand && table.record.places[0] == Place::Exile;
        let lone = takes.len() == 1 && takes_lone(purpose, optional, library_look || exiles_own);
        let together = (library_look && ends)
            .then(|| super::together::Together::look(table, &takes))
            .flatten();
        let pile = (opens == Opens::Picks && exile_cost && in_graveyard && types_need.is_none())
            .then(|| Pile::of(table, &cards));
        let type_picks = type_picks(table, purpose, types_need, &takes);
        let submit = if evidence.is_some() {
            Msg::prompt_submit_alone()
        } else {
            prompt.words.confirm.clone()
        };
        let eligible: Vec<_> = takes.iter().copied().map(card).collect();
        Some(Objects {
            together,
            purpose,
            title: if types_need.is_some() {
                Msg::prompt_exile_card_types_title()
            } else {
                prompt.title.clone()
            },
            limit: super::limits::Limit::open(table, &eligible),
            eligible,
            tray,
            tabs,
            owners: Vec::new(),
            type_picks,
            types_need,
            least: match at_least {
                Some(least) => least.min(most),
                None if optional => 0,
                None => most,
            },
            most,
            picked: opens_picked(purpose, lone, &takes),
            opens,
            ends,
            confirmed: true,
            pile,
            friendly: None,
            aim: None,
            warned: Vec::new(),
            ward_targets: Vec::new(),
            aimed: Vec::new(),
            confirm: submit.clone(),
            several: if evidence.is_some() {
                Msg::default()
            } else {
                prompt.words.counted.clone()
            },
            decline: if evidence.is_some() {
                submit
            } else {
                prompt.words.decline.clone()
            },
            cancel: cancel_cost(table, decision, purpose, own_hand, exile_cost),
            may_target: false,
            marks_earlier: false,
            elsewhere: Vec::new(),
            evidence,
        })
    }
}

/// Whether the only card a choice can take opens picked.
fn takes_lone(purpose: Purpose, optional: bool, starts_empty: bool) -> bool {
    match purpose {
        Purpose::Look => !(optional && starts_empty),
        Purpose::Search => !optional,
        _ => false,
    }
}

/// A hand pick that pays a cost can still be cancelled until confirmed.
fn cancel_cost<L: Layout>(
    table: &Table<'_, L>,
    decision: &DecisionView,
    purpose: Purpose,
    own_hand: bool,
    exile_cost: bool,
) -> Option<Msg> {
    let cost = exile_cost
        || purpose == Purpose::Discard
        || purpose == Purpose::Choose
            && own_hand
            && (vellum_engine::objects_being_chosen(table.shown, table.t).is_some()
                || vellum_engine::chosen_cost_being_paid(table.shown, table.t).is_some_and(
                    |(_, chosen, _)| matches!(chosen.measure, Measure::SharedColor(_)),
                ));
    (decision.cancellable && cost).then(|| decision.prompt.words.cancel.clone())
}

/// The cards the choice shows: those that lie as `lies`, and for a card of an opponent's hand,
/// the hand of each other opponent that has one of `offered`, as where each opponent reveals
/// their hand and one card is chosen among them all.
fn shown_cards<L: Layout>(table: &Table<'_, L>, lies: Lies, offered: &[ObjectId]) -> Vec<ObjectId> {
    let mut cards = table.laid_out(lies, table.record.count);
    if lies.zone != ZoneName::Hand || lies.player == Side::YOU {
        return cards;
    }
    for &slot in offered {
        if cards.contains(&slot) {
            continue;
        }
        if let Some(object) = table.object(slot)
            && object.zone == ZoneName::Hand
        {
            let player = object.owner;
            cards.extend(table.laid_out(Lies { player, ..lies }, 0));
        }
    }
    cards
}

/// Opens a choice from one zone and includes every card the engine offers.
fn zone_picks<L: Layout>(
    table: &Table<'_, L>,
    prompt: &crate::prompt::PromptView,
    cards: &[ObjectId],
    offered: &[ObjectId],
    graveyard_cost: bool,
) -> Option<(Opens, Vec<ObjectId>)> {
    let about = |&slot: &ObjectId| prompt.about.contains(&slot);
    let (opens, takes) = match prompt.part {
        // A yes picks among the cards the question is about.
        PartName::Whether => (
            Opens::Whether,
            cards.iter().copied().filter(about).collect(),
        ),
        // Any card of the hand: one of those asked about alone, or the cards a no asks for.
        PartName::Instead => (
            Opens::Instead(cards.iter().copied().filter(about).map(card).collect()),
            cards.to_vec(),
        ),
        // A cost takes any of a graveyard's cards it accepts, whichever the engine offers first.
        PartName::Pick if graveyard_cost => (Opens::Picks, accepted(table, cards)),
        PartName::Pick => (Opens::Picks, table.takes(cards, offered)),
        _ => return None,
    };
    // A card offered that the cards laid out do not show is still one to pick.
    let missing = offered.iter().copied().filter(|slot| !takes.contains(slot));
    let takes = match opens {
        Opens::Picks => takes.iter().copied().chain(missing).collect(),
        _ => takes,
    };
    Some((opens, takes))
}

/// Those of `cards`, a graveyard's, that the cost being paid accepts: the creature cards for
/// "Exile one or more creature cards from your graveyard".
fn accepted<L: Layout>(table: &Table<'_, L>, cards: &[ObjectId]) -> Vec<ObjectId> {
    let (Some((_, chosen, words)), Some(d)) = (
        vellum_engine::chosen_cost_being_paid(table.shown, table.t),
        table.d,
    ) else {
        return cards.to_vec();
    };
    let accepts = |slot: &ObjectId| {
        L::Slot::from_num(slot.0).is_some_and(|slot| {
            (chosen.filter).matches(table.shown, table.t, slot, d.player, &words)
        })
    };
    cards.iter().copied().filter(accepts).collect()
}

/// The cards shown in the chooser. The player's own hand stays on the table.
fn zone_tray<L: Layout>(
    table: &Table<'_, L>,
    cards: &[ObjectId],
    takes: &[ObjectId],
    own_hand: bool,
    searched: bool,
) -> Vec<ObjectId> {
    if own_hand {
        Vec::new()
    } else if searched {
        // What a search can find, by name: the library's order is not the viewer's to
        // learn ([CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a): the
        // shuffle that follows leaves it so "that no player knows their order").
        let name = |&slot: &ObjectId| table.object(slot).and_then(|o| o.name.clone());
        let mut found = takes.to_vec();
        sorting::by_key(&mut found, |slot| (name(slot), *slot));
        found
    } else {
        cards.to_vec()
    }
}

/// The card types of each card a pick may take, for a choice that takes one card of each type
/// or a cost that asks for card types among them; none for any other. A choice by the types of
/// the spells cast this turn counts only those types ([`Purpose::TakeByCastType`]).
fn type_picks<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
    types_need: Option<u8>,
    takes: &[ObjectId],
) -> Vec<(ObjectId, vellum_engine::card::Types)> {
    if !purpose.takes_by_type() && types_need.is_none() {
        return Vec::new();
    }
    let cast = (table.d)
        .filter(|_| purpose == Purpose::TakeByCastType)
        .map(|d| table.shown.noncreature_types_cast(d.player));
    takes
        .iter()
        .filter_map(|&slot| {
            let object = L::Slot::from_num(slot.0)?;
            let types = table.shown.types(table.t, object);
            Some((slot, cast.map_or(types, |cast| types.intersection(cast))))
        })
        .collect()
}

/// The number of card types a cost being paid asks for among the cards it exiles, if it asks
/// for any ([`Measure::CardTypes`]).
fn types_asked<L: Layout>(table: &Table<'_, L>) -> Option<u8> {
    let (_, chosen, _) = vellum_engine::chosen_cost_being_paid(table.shown, table.t)?;
    match chosen.measure {
        Measure::CardTypes(n) => Some(n),
        _ => None,
    }
}

/// The cards of `takes` a pick from a zone opens with picked: every one for an opening hand's
/// actions, the lone card a look or a search can take, or none.
fn opens_picked(purpose: Purpose, lone: bool, takes: &[ObjectId]) -> Vec<Subject> {
    if purpose == Purpose::OpeningHand {
        takes.iter().copied().map(card).collect()
    } else if lone {
        vec![card(takes[0])]
    } else {
        Vec::new()
    }
}

/// A pile whose cards the engine takes from the bottom up, each above the one before, so
/// that every set of cards is one sequence of answers: a graveyard a cost exiles cards from.
/// Of interchangeable cards it offers the lowest, and it asks nothing where one answer is
/// left.
#[derive(Clone, Debug)]
pub(in crate::prompt) struct Pile {
    /// The cards from the bottom up, each with its kind: the place in the pile of the lowest
    /// card it is interchangeable with.
    cards: Vec<(ObjectId, usize)>,
}

impl Pile {
    /// The pile of `cards`, listed from the top down, on `table`.
    pub(in crate::prompt) fn of<L: Layout>(table: &Table<'_, L>, cards: &[ObjectId]) -> Pile {
        let up: Vec<ObjectId> = cards.iter().rev().copied().collect();
        let kind = |i: usize| {
            (0..i)
                .find(|&lower| !table.takes(&up[i..=i], &up[lower..=lower]).is_empty())
                .unwrap_or(i)
        };
        Pile {
            cards: (up.iter().enumerate())
                .map(|(i, &slot)| (slot, kind(i)))
                .collect(),
        }
    }

    /// The picks that take cards of the kinds of `picked`, as many of each, in the engine's
    /// order: the lowest card of a kind still wanted, then the next above it, up the pile.
    /// Taking the lowest card of a kind leaves every later choice the picked one would, so the
    /// plan is legal whenever the picks are. The engine offers whatever cards above the last
    /// taken keep the cost payable: for an exact count those leave enough cards above for the
    /// rest, and for delve those leave enough for the generic mana that mana cannot pay. A pick
    /// with one answer is not asked, so the run skips a card of the plan that the engine
    /// took itself ([`Step::Upward`](crate::prompt::held::Step::Upward)).
    pub(in crate::prompt) fn asked(&self, picked: &[Subject]) -> VecDeque<Subject> {
        let kind_of = |on: &Subject| {
            let (_, kind) = (self.cards.iter()).find(|(slot, _)| card(*slot) == *on)?;
            Some(*kind)
        };
        let mut wanted: Vec<usize> = picked.iter().filter_map(kind_of).collect();
        (self.cards.iter())
            .filter_map(|&(slot, kind)| {
                let w = wanted.iter().position(|&k| k == kind)?;
                wanted.swap_remove(w);
                Some(card(slot))
            })
            .collect()
    }
}

/// Whether a choice for `purpose` of the cards that lie as `lies` searches: a whole library, or
/// several zones, such as a graveyard, a hand and a library, where some card of `offered`,
/// those the open decision on `table` offers, lies elsewhere than as `lies`. A search of several
/// zones lays out what it can find in all of them, as a search of a library does.
fn searches<L: Layout>(
    table: &Table<'_, L>,
    purpose: Purpose,
    lies: Lies,
    offered: &[ObjectId],
) -> bool {
    let elsewhere = |slot: &ObjectId| {
        (table.object(*slot)).is_some_and(|o| o.zone != lies.zone || o.owner != lies.player)
    };
    let several = purpose.is_search() && offered.iter().any(elsewhere);
    (lies.zone == ZoneName::Library || several) && table.record.count == 0
}

#[cfg(test)]
mod tests {
    use vellum_engine::card::{CardDef, Face};
    use vellum_engine::event::Sink;
    use vellum_engine::state::{Zone, ZoneKey};
    use vellum_engine::{CardTable, Format, GameTable, Large, Observation, Profile, Seat, State};

    /// During a controlled library search, only the searching seat and the controlling seat may
    /// see the library; a third seat learns none of its cards (CR 724.4).
    #[test]
    fn controlled_search_keeps_library_private_from_third_seat() {
        static LEADER: CardDef = CardDef {
            name: "Test Leader",
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                supertypes: vellum_card::Supertypes::LEGENDARY,
                types: vellum_card::Types::CREATURE,
                ..Face::EMPTY
            }],
            tokens: &[],
        };
        static CARD: CardDef = CardDef {
            name: "Hidden Card",
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face::EMPTY],
            tokens: &[],
        };
        static CARDS: CardTable = CardTable::new(&[&LEADER, &CARD]);
        let deck: &[(u8, &str)] = &[(10, CARD.name)];
        let leader: &[(u8, &str)] = &[(1, LEADER.name)];
        let table = GameTable::with_commanders(
            Format::commander(),
            &CARDS,
            &[deck, deck, deck],
            &[leader, leader, leader],
            &[],
        )
        .unwrap();
        let mut s = State::<Large>::deal(&table, 1, Profile::EXACT).unwrap();
        let mut sink = Sink::off();
        let library = s.zone(ZoneKey::Of(Seat::P1, Zone::Library));
        assert!(!library.is_empty());

        let prev = s.begin_scoped_control(Seat::P1, Seat::P2);
        s.look(&mut sink, Seat::P1, library);

        assert_eq!(s.decider(Seat::P1), Seat::P2);
        assert_eq!(s.decider(Seat::P0), Seat::P0);
        assert_eq!(s.decider(Seat::P2), Seat::P2);

        let viewer_controller = Observation::new(&s, Seat::P2);
        let viewer_searcher = Observation::new(&s, Seat::P1);
        let viewer_other = Observation::new(&s, Seat::P0);
        for &slot in s.library(Seat::P1) {
            assert!(viewer_controller.knows(slot));
            assert!(viewer_searcher.knows(slot));
            assert!(!viewer_other.knows(slot));
        }

        s.end_scoped_control(prev);
        assert_eq!(s.decider(Seat::P1), Seat::P1);
    }
}
