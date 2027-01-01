//! Checks whether a standalone yes/no and the next choice could be one prompt.

use vellum_engine::card::{Purpose, Shape};
use vellum_engine::event::{Event, Reason};
use vellum_engine::ids::SlotId;
use vellum_engine::state::{CastStep, Pending};
use vellum_engine::{
    Bitboard, Decision, DecisionKind, GameTable, Layout, Scratch, Seat, State, Zone, ZoneKey,
    paused_events, view,
};
use vellum_scenario::prelude::TurnStep;

#[derive(Default)]
pub(super) struct PromptSequence {
    /// Whether the scenario's card says "you may mill".
    pub(super) may_mill: bool,
    previous_question: Option<YesNoQuestion>,
}

struct YesNoQuestion {
    player: Seat,
    step: (u16, TurnStep),
    purpose: Purpose,
    offers_mana: bool,
    hand_count: u32,
    resolution: Option<ResolutionAtQuestion>,
}

struct ResolutionAtQuestion {
    card: Option<usize>,
    event_count: usize,
}

impl ResolutionAtQuestion {
    fn seen_card_or_created_attacker<L: Layout>(
        &self,
        table: &GameTable,
        state: &State<L>,
        scratch: &mut Scratch<L>,
        d: &Decision<L>,
    ) -> bool {
        let aims_attacker = d.kind == DecisionKind::AttackTarget;
        let casts = d.kind == DecisionKind::CastOffer;
        if self.card.is_none() && !aims_attacker && !casts {
            return false;
        }
        // The next prompt can read a reveal that has already been shown, offer to cast a card
        // the player has since looked at (Galvanoth's "you may look at the top card ... You may
        // cast it": the question can't be folded into an offer that would show the card before
        // the player agreed to look) or aim a token that has already been created. Replays include the whole resolution, so only
        // examine events since the yes/no question.
        paused_events(state, table, scratch)
            .into_iter()
            .skip(self.event_count)
            .any(|tagged| match tagged.event {
                Event::Reveal { player, slot, .. } => {
                    player == d.player && self.card == Some(slot.index())
                }
                Event::LookedAt(look) => {
                    casts && look.viewer == d.player && d.about.contains(look.slot)
                }
                Event::TokensCreated { controller, tokens } => {
                    aims_attacker && controller == d.player && !(tokens & d.about).is_empty()
                }
                _ => false,
            })
    }
}

impl YesNoQuestion {
    fn check_choice<L: Layout>(
        &self,
        table: &GameTable,
        state: &State<L>,
        d: &Decision<L>,
        scratch: &mut Scratch<L>,
        may_mill: bool,
        at: &str,
    ) {
        // Druidic Ritual's "You may mill three cards. Then return ...": the pick from the
        // graveyard follows either answer, and which cards it offers is unknown until the
        // player has answered, so the question can't be folded into it.
        // A paused resolution is replayed from its start, so the cards it mills are not yet in
        // the graveyard of `state`: its events name them.
        let mut graveyard: Bitboard<L::Slot> = state.graveyard(d.player).iter().copied().collect();
        for tagged in paused_events(state, table, scratch) {
            if let Event::ZoneChange {
                object,
                reason: Reason::Mill,
                ..
            } = tagged.event
            {
                graveyard.insert(object.slot);
            }
        }
        let picks_after_may_mill = may_mill
            && self.purpose == Purpose::May
            && matches!(state.pending(), Pending::Resolving(_))
            && (super::offered(d) & !graveyard).is_empty();
        // A card drawn after a yes/no can itself be chosen, as with Sylvan Library.
        let visible = view(state, table, scratch);
        let drew_before_choice = {
            let held = visible.zone(ZoneKey::Of(d.player, Zone::Hand));
            visible.unstacked(held).count() > self.hand_count
        };
        // UI Conventions, exception 3 ("No question before a choice"): a standalone yes/no
        // ("may") must not be followed directly by a choice that the same ability makes
        // (a search is excluded here because declining to search skips the shuffle, and so is the
        // choice of which zones it looks in, which comes first).
        // A trigger announces its targets after the resolving ability asked for payment. When
        // an opponent chooses a target, the trigger can first ask which opponent will choose.
        // A spell cast during resolution (madness) also asks for its own targets, and for X if
        // its madness cost has X (declining puts it into the graveyard without casting it, so the
        // yes/no cannot fold into choosing X). A copy can keep the original's target or take a
        // new one once the player has agreed to make it.
        let asks_for_targets = match state.pending() {
            Pending::Casting(c) => {
                self.resolution.is_some()
                    && c.triggered()
                    && (d.prompt.purpose == Purpose::Target || c.step == CastStep::TargetChooser)
            }
            Pending::Resolving(_) => {
                matches!(d.prompt.purpose, Purpose::Target | Purpose::Retarget)
                    || (self.purpose == Purpose::Madness && d.prompt.purpose == Purpose::X)
            }
            _ => false,
        };
        // Agreeing to pay mana in a resolving ability (for example, Phantasmal Forces' upkeep
        // paid through Phyrexian Altar, or Arni Metalbrow's "you may pay {1}{R}. If you do, you
        // may put a creature card from your hand...") cannot be folded into the mana payment or
        // the choice gated behind paying mana.
        let pays_offered_mana =
            self.offers_mana && matches!(state.pending(), Pending::Resolving(_));
        let seen_or_created = self.resolution.as_ref().is_some_and(|previous| {
            previous.seen_card_or_created_attacker(table, state, scratch, d)
        });
        // Cipher's encode pick is already optional (`ChooseUpTo` with `Done` to decline); a
        // preceding yes/no belongs to an earlier instruction of the same spell (for example,
        // Hidden Strings' "you may tap or untap another target permanent").
        let searches = d.prompt.purpose.is_search() || d.prompt.purpose == Purpose::SearchZone;
        // An optional dig ("you may look at the top X cards of your library. If you do, put one
        // on top and the rest on the bottom in any order") cannot fold its yes/no into the
        // `Arrange` chooser: opening the chooser would show private library cards before the
        // player agreed to look, and declining leaves the library untouched.
        let arranges_after_may = self.purpose == Purpose::May
            && matches!(state.pending(), Pending::Resolving(_))
            && d.prompt.purpose == Purpose::Arrange;
        // A replacement can ask whether to move each card to a library. The owner can only
        // order the cards after those answers establish which cards are going there.
        let orders_replaced_moves =
            self.purpose == Purpose::Move && d.prompt.purpose == Purpose::PileOrder;
        // Ordering triggered abilities is not a choice of the ability that asked: the game
        // puts them on the stack after it resolves (CR 603.3b), as with the enters abilities
        // of the token copies that myriad's "may" created.
        if !asks_for_targets
            && d.prompt.purpose != Purpose::TriggerOrder
            && !pays_offered_mana
            && d.prompt.purpose != Purpose::Mulligan
            && d.prompt.purpose != Purpose::EncodeCreature
            && !searches
            && !arranges_after_may
            && !orders_replaced_moves
            && !drew_before_choice
            && !picks_after_may_mill
            && !seen_or_created
        {
            panic!("yes/no question followed directly by a choice: {at}");
        }
    }
}

impl PromptSequence {
    pub(super) fn check<L: Layout>(
        &mut self,
        table: &GameTable,
        state: &State<L>,
        d: &Decision<L>,
        at: &str,
    ) {
        let mut scratch = Scratch::recording();
        let step = (state.turn().number(), state.turn().step());
        // Provoke's controller answers the may question. The other player declares blockers
        // in a different step.
        if let Some(question) = &self.previous_question
            && question.player == d.player
            && question.step == step
            && !matches!(d.kind, DecisionKind::Priority | DecisionKind::YesNo)
        {
            question.check_choice(table, state, d, &mut scratch, self.may_mill, at);
        }
        self.previous_question = (d.kind == DecisionKind::YesNo
            && d.prompt.shape() == Shape::YesNo)
            .then(|| YesNoQuestion {
                player: d.player,
                step,
                purpose: d.prompt.purpose,
                offers_mana: !d.prompt.cost.is_zero(),
                hand_count: {
                    let seen = view(state, table, &mut scratch);
                    let held = seen.zone(ZoneKey::Of(d.player, Zone::Hand));
                    seen.unstacked(held).count()
                },
                resolution: matches!(state.pending(), Pending::Resolving(_)).then(|| {
                    ResolutionAtQuestion {
                        card: d.about.one_per_stack().sole().map(SlotId::index),
                        event_count: paused_events(state, table, &mut scratch).len(),
                    }
                }),
            });
    }
}
