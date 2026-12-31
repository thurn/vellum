//! Positions for a card that no other opening could play: each sets up what one kind of card
//! waits for, and is made only for a card whose definition asks for it.

use vellum_card::{
    CardDef, ChoiceEffect, Colors, DraftNotes, Effect, FaceIx, Filter, ManaCost, TurnStep,
};
use vellum_scenario::{P0, P1};
use vellum_scenario_types::THEM;

use super::{Opening, lands_for_mana_spent};
use crate::derive::instructions;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::{CARDS, names, props};

/// Whether any filter of `def`, or a part of one, passes `test`.
fn filters(def: &CardDef, test: impl Fn(&Filter) -> bool) -> bool {
    let mut found = false;
    def.filters(&mut |filter| found |= test(filter));
    found
}

pub(in crate::derive) fn situation_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    // An Attraction is never cast. Every one of them has the 6 lit (CR 717.4).
    if CARDS.attractions().iter().any(|card| card.name == def.name) {
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut out = Opening::new(def, place, "visited");
        out.start = out.start.visits(P0, 6);
        // What a visit targets: a creature of yours, or a creature card in your graveyard.
        out.permanent(P0, props::VANILLA.card);
        let mine = &mut out.start.setup.players[P0.index()];
        mine.graveyard = Vec::leak([mine.graveyard, &[props::VANILLA.card]].concat());
        out.admit(def, props::VANILLA.card);
        out.stimuli.push(Stimulus::Resolve);
        openings.push(out);
        return openings;
    }
    // A target that attacks, blocks or goes unblocked, as with "target blocking Wall you
    // control" (Glyph of Destruction): the opponent attacks, and the walk tries each block.
    if filters(def, |f| {
        matches!(f, Filter::Attacking | Filter::Blocking | Filter::Unblocked)
    }) {
        let mut out = Opening::new(def, Place::Hand, "cast after blocks on the opponent's turn");
        out.permanent(P0, names::WALL_OF_STONE);
        out.admit(def, names::WALL_OF_STONE);
        out.own_turn(P1);
        out.stimuli.extend([
            Stimulus::PassUntil(LAST_TURN, TurnStep::DeclareBlockers),
            Stimulus::PassPriorityTo(P0),
        ]);
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    // A spell that targets something of yours, to respond to (Teferi's Response).
    if filters(def, |f| matches!(f, Filter::Targets { .. })) {
        let mut out = Opening::new(def, Place::Hand, "cast after a spell aimed at your land");
        out.permanent(P0, names::FOREST);
        out.permanent(P1, names::ISLAND);
        out.permanent(P1, names::ISLAND);
        out.own_turn(P1);
        out.cast(def, P1, names::BOOMERANG);
        out.stimuli.push(Stimulus::Aim(THEM.targets(names::FOREST)));
        out.stimuli.push(Stimulus::PassPriorityTo(P0));
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    // Colors chosen as the card was drafted (Regicide).
    if filters(def, |f| matches!(f, Filter::ColorNotedInDraft(_))) {
        let notes = DraftNotes {
            card: def.name,
            colors: Colors::ALL,
            ..DraftNotes::NONE
        };
        let mut out = Opening::new(def, Place::Hand, "cast with every color noted");
        out.start = out.start.noted_draft(P0, Vec::leak(vec![notes]));
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    // "Each player chooses from the lands they control a land of each basic land type": a
    // script names a card, which can't say whether the tapped or the untapped Island is meant,
    // so only the lands that pay for the spell start here.
    let chooses_of_each = def
        .front()
        .abilities
        .iter()
        .flat_map(instructions)
        .any(|(e, _)| {
            e.any(&|e| {
                matches!(
                    e,
                    Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach { .. })
                )
            })
        });
    if chooses_of_each && let Some(lands) = lands_for_mana_spent(def.front().cost, ManaCost::NONE) {
        let mut out = Opening::new(def, Place::Hand, "cast with every land tapped");
        out.start.setup.players[P0.index()].permanents = Vec::leak(lands);
        out.cast(def, P0, def.name);
        openings.push(out);
    }
    openings
}
