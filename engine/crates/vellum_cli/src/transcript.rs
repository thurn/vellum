//! A game's transcript: omniscient text for a human reader. Each turn opens with both
//! players' life, library size, hand and board (power and toughness, counters, tapped); every
//! decision the engine asked follows on one line, with who decided, its kind, the candidates
//! in short labels and the choice. What happened in between, as the engine's events tell it
//! (spells resolving or countered, creatures dying, damage, life gained), comes before the
//! decision it led to, on lines that start with `*`.

use std::collections::HashMap;
use std::fmt::Write;

use vellum_engine::card::{CastingOption, ObjectAbility, RewritingKeyword};
use vellum_engine::event::{Event, Reason, Recipient};
use vellum_engine::state::ObjectRef;
use vellum_engine::{
    Candidates, Choice, Decision, GameTable, Layout, Opt, Outcome, Seat, SlotId, State, Zone,
};
use vellum_session::format::{candidate, format_board, object_name as name};

pub struct Transcript {
    names: Vec<String>,
    text: String,
    turn: Option<u16>,
    /// The name of each object seen at a decision, by slot, with its incarnation: events
    /// name objects by slot, and a token that has left the battlefield is gone by the time
    /// its events are written. Keyed by the slot's index, which a game widened from `Small`
    /// into `Large` keeps.
    seen: HashMap<usize, (u16, String, Option<Seat>)>,
}

/// Each candidate of `d` in `s` as a transcript labels it, in the decision's order.
pub fn labels<L: Layout>(t: &GameTable, s: &State<L>, d: &Decision<L>) -> Vec<String> {
    match &d.candidates {
        Candidates::Objects(_) => (d.object_candidates())
            .map(|slot| candidate(t, s, slot))
            .collect(),
        Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => {
            d.candidates.options().map(|o| option(t, s, o)).collect()
        }
    }
}

/// The same label for just the chosen candidate.
pub fn label<L: Layout>(t: &GameTable, s: &State<L>, d: &Decision<L>, c: Choice) -> String {
    match &d.candidates {
        Candidates::Objects(_) => candidate(t, s, d.candidates.object(c).unwrap()),
        Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => {
            option(t, s, d.candidates.option(c).unwrap())
        }
    }
}

impl Transcript {
    /// A transcript of a game between the agents named for each seat.
    pub fn new<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> Transcript {
        Transcript {
            names: names.into_iter().map(|n| n.as_ref().to_owned()).collect(),
            text: String::new(),
            turn: None,
            seen: HashMap::new(),
        }
    }

    /// Adds a line of the reader's own.
    pub fn note(&mut self, line: &str) {
        let _ = writeln!(self.text, "{line}");
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    fn who(&self, p: Seat) -> String {
        format!("P{} {}", p.get(), self.names[p.index()])
    }

    /// Records decision `d` and its answer `c`, after what `happened` since the previous
    /// decision, opening a new turn first if one began. Returns the answer's label.
    pub fn decision<L: Layout>(
        &mut self,
        t: &GameTable,
        s: &State<L>,
        d: &Decision<L>,
        c: Choice,
        happened: &[Event<L>],
    ) -> String {
        // Events before the first step of a new turn belong to the preceding turn.
        let split = happened
            .iter()
            .position(|e| matches!(e, Event::StepBegins { turn, .. } if Some(*turn) != self.turn))
            .unwrap_or(happened.len());
        self.events(t, s, &happened[..split]);
        let turn = s.turn();
        if self.turn != Some(turn.number()) {
            self.turn = Some(turn.number());
            self.board(t, s);
        }
        self.events(t, s, &happened[split..]);
        self.remember(t, s);
        let labels = labels(t, s, d);
        let chosen = label(t, s, d, c);
        let _ = writeln!(
            self.text,
            "  {:<9} {:<14} {}  -> {}",
            self.who(d.player),
            format!("{:?}", d.kind),
            labels.join(" | "),
            chosen,
        );
        chosen
    }

    /// Both players at the start of a turn.
    fn board<L: Layout>(&mut self, t: &GameTable, s: &State<L>) {
        self.text.push('\n');
        for line in format_board(t, s, None, |p| self.who(p)) {
            let _ = writeln!(self.text, "{line}");
        }
    }

    /// Remembers the name and owner of every object on the battlefield or the stack.
    fn remember<L: Layout>(&mut self, t: &GameTable, s: &State<L>) {
        let stack = s.stack().iter().filter_map(|e| e.spell().map(|r| r.slot));
        for slot in s.battlefield().iter().copied().chain(stack) {
            let o = s.object(slot);
            self.seen
                .insert(slot.index(), (o.incarnation(), name(t, s, slot), o.owner()));
        }
    }

    /// The name of an object an event refers to: as it is now if it is still that object,
    /// else as it was last seen, for one that has since changed zones or ceased to exist.
    fn called<L: Layout>(&self, t: &GameTable, s: &State<L>, r: ObjectRef<L>) -> String {
        let o = s.object(r.slot);
        if o.zone() != Zone::Nowhere && o.incarnation() == r.incarnation {
            return name(t, s, r.slot);
        }
        match self.last_seen(r) {
            Some((n, _)) => n.clone(),
            None => name(t, s, r.slot),
        }
    }

    /// The owner of an object an event refers to, as for [`Transcript::called`]: a token
    /// that has ceased to exist has none now, and a card in a shared library or graveyard has
    /// none at all.
    fn owner<L: Layout>(&self, s: &State<L>, r: ObjectRef<L>) -> Option<Seat> {
        let o = s.object(r.slot);
        if o.zone() != Zone::Nowhere && o.incarnation() == r.incarnation {
            return o.owner();
        }
        self.last_seen(r).map_or(o.owner(), |(_, &owner)| owner)
    }

    /// How the object was last seen at a decision, if it was that object or the one it
    /// became by changing zones.
    fn last_seen<L: Layout>(&self, r: ObjectRef<L>) -> Option<(&String, &Option<Seat>)> {
        self.seen
            .get(&r.slot.index())
            .filter(|(incarnation, _, _)| {
                *incarnation == r.incarnation || incarnation.wrapping_add(1) == r.incarnation
            })
            .map(|(_, n, owner)| (n, owner))
    }

    /// One line for each event a reader needs to follow the game.
    fn events<L: Layout>(&mut self, t: &GameTable, s: &State<L>, happened: &[Event<L>]) {
        for e in happened {
            let line = match *e {
                Event::ZoneChange {
                    object,
                    from,
                    to,
                    reason,
                    ..
                } => zone_change(
                    &self.called(t, s, object),
                    self.owner(s, object),
                    from,
                    to,
                    reason,
                ),
                Event::Damage {
                    source, to, amount, ..
                } => {
                    let to = match to {
                        Recipient::Player(p) => format!("P{}", p.get()),
                        Recipient::Permanent(r) => self.called(t, s, r),
                    };
                    Some(format!(
                        "{} deals {amount} damage to {to}",
                        self.called(t, s, source)
                    ))
                }
                Event::LifeGain { player, amount } => {
                    Some(format!("P{} gains {amount} life", player.get()))
                }
                Event::Attack { player, attackers } => {
                    // Attackers are declared together; listed in the candidate order.
                    let names: Vec<String> = L::Slot::all()
                        .filter(|&slot| (attackers).contains(slot))
                        .map(|a| self.called(t, s, s.object_ref(a)))
                        .collect();
                    Some(format!(
                        "P{} attacks with {}",
                        player.get(),
                        names.join(", ")
                    ))
                }
                Event::GainControl { object, player } => Some(format!(
                    "P{} gains control of {}",
                    player.get(),
                    self.called(t, s, object)
                )),
                Event::CoinFlip { player, won, .. } => Some(format!(
                    "P{} {} a coin flip",
                    player.get(),
                    if won { "wins" } else { "loses" }
                )),
                Event::CoinFace {
                    player,
                    heads,
                    source,
                    about,
                } => Some(format!(
                    "P{} flips {} for {}",
                    player.get(),
                    if heads { "heads" } else { "tails" },
                    self.called(t, s, about.unwrap_or(source))
                )),
                Event::DieRolled {
                    player,
                    sides,
                    result,
                    ..
                } => Some(format!("P{} rolled {result} on a d{sides}", player.get())),
                _ => None,
            };
            if let Some(line) = line {
                let _ = writeln!(self.text, "    * {line}");
            }
        }
    }

    /// Records how the game ended.
    pub fn end<L: Layout>(
        &mut self,
        t: &GameTable,
        s: &State<L>,
        outcome: Outcome,
        happened: &[Event<L>],
    ) {
        self.events(t, s, happened);
        let result = match outcome {
            Outcome::Win(p) => format!("{} wins", self.who(p)),
            Outcome::Draw => "a draw".to_owned(),
            Outcome::Stalled(reason) => format!("stalled ({reason:?})"),
        };
        let _ = writeln!(
            self.text,
            "\n== {result} on turn {}; life {} to {} ==",
            s.turn().number(),
            s.player(Seat::P0).life(),
            s.player(Seat::P1).life()
        );
    }
}

/// A zone change worth a line: spells resolving or countered, permanents leaving the
/// battlefield, tokens created, cards discarded or exiled. Draws, shuffles and lands played
/// are left out; the decisions and each turn's hands show them.
fn zone_change(
    n: &str,
    owner: Option<Seat>,
    from: Zone,
    to: Zone,
    reason: Reason,
) -> Option<String> {
    // A card in a shared library or graveyard has no owner.
    let whose = owner.map_or_else(|| "the shared".to_owned(), |o| format!("P{}'s", o.get()));
    Some(match (from, to, reason) {
        (_, _, Reason::Counter) => format!("{n} is countered"),
        (Zone::Stack, Zone::Battlefield, _) | (Zone::Stack, _, Reason::Resolve) => {
            format!("{n} resolves")
        }
        (Zone::Stack | Zone::Battlefield, Zone::Hand, _) => {
            format!("{n} is returned to {whose} hand")
        }
        (_, Zone::Battlefield, Reason::Created) => format!("{n} is created"),
        (_, Zone::Battlefield, Reason::Return) => format!("{n} returns to the battlefield"),
        (Zone::Battlefield, Zone::Graveyard, Reason::Destroy) => format!("{n} is destroyed"),
        (Zone::Battlefield, Zone::Graveyard, Reason::Sacrifice) => format!("{n} is sacrificed"),
        (Zone::Battlefield, Zone::Graveyard, _) => format!("{n} dies"),
        (Zone::Battlefield, Zone::Library, _) => format!("{n} is put into {whose} library"),
        (Zone::Battlefield, Zone::Exile, _) => format!("{n} is exiled"),
        (Zone::Hand, Zone::Graveyard, Reason::Discard | Reason::RandomDiscard) => match owner {
            Some(owner) => format!("P{} discards {n}", owner.get()),
            None => format!("{n} is discarded"),
        },
        (Zone::Hand, Zone::Battlefield, Reason::Discard | Reason::RandomDiscard) => {
            format!("{n} is discarded onto the battlefield")
        }
        (Zone::Hand, Zone::Library, Reason::Discard | Reason::RandomDiscard) => {
            format!("{n} is discarded onto the top of {whose} library")
        }
        (Zone::Hand, Zone::Exile, _) => format!("{n} is exiled from {whose} hand"),
        _ => return None,
    })
}

/// A short label for one option.
fn option<L: Layout>(t: &GameTable, s: &State<L>, o: Opt<L>) -> String {
    let named = |slot| name(t, s, slot);
    match o {
        Opt::Pass => "pass".to_owned(),
        Opt::PlayLand(slot) => format!("play {}", named(slot)),
        Opt::PlayLandFace { slot, face } => format!("play the {face:?} face of {}", named(slot)),
        Opt::Play => "play first".to_owned(),
        Opt::Draw => "draw first".to_owned(),
        Opt::Keep => "keep".to_owned(),
        Opt::Mulligan => "mulligan".to_owned(),
        Opt::FreeMulligan => "free mulligan".to_owned(),
        Opt::Trigger(i) => {
            let trigger = s.triggers()[Into::<usize>::into(i)];
            format!(
                "{} trigger",
                t.def(trigger.of.card).face_name(trigger.of.face)
            )
        }
        Opt::Yes => "yes".to_owned(),
        Opt::No => "no".to_owned(),
        Opt::Done => "done".to_owned(),
        Opt::Attack { slot, band: None } => format!("attack with {}", named(slot)),
        Opt::Attack {
            slot,
            band: Some(first),
        } if slot == first => {
            format!("start a band with {}", named(slot))
        }
        Opt::Attack {
            slot,
            band: Some(first),
        } => {
            format!("attack with {} in {}’s band", named(slot), named(first))
        }
        Opt::AttackAll(slot) => format!("attack with every {}", named(slot)),
        Opt::Defender(None) => "the player".to_owned(),
        Opt::AttackPlayer(player) => format!("player {}", player.index() + 1),
        Opt::Defender(Some(slot)) | Opt::Object(slot) => named(slot),
        Opt::Block(slot) => format!("block with {}", named(slot)),
        Opt::Lethal(slot) => format!("lethal to {}", named(slot)),
        Opt::Cast { slot, how } => {
            let (face, costs) = how.parts();
            if face.is_face_down() {
                return "cast a face-down spell".to_owned();
            }
            let spell = s.copiable(slot).turned(t, face);
            let mut text = format!("cast {}", spell.name(t));
            for option in costs.paid(spell.face(t), t.keyed_grants()) {
                text.push_str(option_words(option));
            }
            text
        }
        Opt::Activate { slot, ability } => match ability {
            ObjectAbility::Own(i) => {
                let a = &s.definition(slot).face(t).abilities[i.index()];
                match a.cost().loyalty_change() {
                    Some(l) => format!("{} {l:+}", named(slot)),
                    None => format!("activate {} #{i}", named(slot)),
                }
            }
            ObjectAbility::Granted(k) | ObjectAbility::CardGrant(k) => {
                format!("activate {} granted #{k}", named(slot))
            }
            ObjectAbility::Merged(place, i) => {
                format!("activate {} merged {place} #{i}", named(slot))
            }
            ObjectAbility::Lent(row, k) => {
                format!("activate {} lent {row} #{k}", named(slot))
            }
        },
        Opt::Mana { slot, color } => format!("tap {} for {}", named(slot), color.index()),
        Opt::ConvokeHybrid { slot, pair } => {
            format!("convoke {} for hybrid mask {pair}", named(slot))
        }
        Opt::Pool(color) => format!("spend pool {}", color.index()),
        Opt::Number(n) => n.to_string(),
        Opt::Plan(i) => format!("plan {}", Into::<usize>::into(i) + 1),
        Opt::Player(p) => format!("P{}", p.get()),
        Opt::Ability(_) => match o.object_named(s) {
            Some(source) => format!("{}'s ability", named(source)),
            None => "an ability".to_owned(),
        },
        Opt::TurnFaceUp(slot) => format!("turn {} face up", named(slot)),
        Opt::Unlock { slot, door } => format!("unlock the {door:?} door of {}", named(slot)),
        Opt::PlotTop(slot) => format!("plot {} from their library", named(slot)),
        Opt::Lock { slot, door } => format!("lock the {door:?} door of {}", named(slot)),
        Opt::CancelDelayed(at) => format!("pay for {}", s.delayed_card(t, at)),
        Opt::EndEffect(at) => format!("pay to end the effect of {}", s.effect_card(t, at)),
        Opt::PayLifeForMana { life, color } => format!("pay {life} life for {}", color.index()),
        Opt::Companion => "put their companion into their hand".to_owned(),
    }
}

/// How a cast that pays `option` reads after "cast <name>": " kicked", " for dash".
fn option_words(option: CastingOption) -> &'static str {
    match option {
        CastingOption::Kicker { .. } => " kicked",
        CastingOption::StickerKicker(_) => " with sticker kicker",
        CastingOption::Offspring(_) => " with offspring",
        CastingOption::Replicate { .. } => " replicated",
        CastingOption::ReducingSacrifice { .. } | CastingOption::OptionalSacrificeMany { .. } => {
            " with sacrifices"
        }
        CastingOption::ReducingExileFromHand { .. }
        | CastingOption::ReducingExileFromGraveyard { .. } => " exiling cards",
        CastingOption::ReducingTap { .. } => " tapping creatures",
        // It is listed on the face, and never one of the options a cast is made with.
        CastingOption::Assist => "",
        CastingOption::RemoveCountersForReduction { .. } => " removing counters",
        CastingOption::Impending { .. } => " for impending",
        CastingOption::Awaken { .. } => " for awaken",
        CastingOption::Rewritten { keyword, .. } => match keyword {
            RewritingKeyword::Overload => " overloaded",
            RewritingKeyword::Cleave => " for cleave",
        },
        CastingOption::Evoke { .. } => " for evoke",
        CastingOption::Dash(_) => " for dash",
        CastingOption::Warp { .. } => " for warp",
        CastingOption::Alternative { .. }
        | CastingOption::AlternativeAsInstant { .. }
        | CastingOption::AlternativeFrom { .. } => " for its alternative cost",
        CastingOption::Escape { .. } => " with escape",
        CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. } => " with flashback",
        CastingOption::Mutate { .. } => " for mutate",
        CastingOption::Morph(_)
        | CastingOption::Megamorph(_)
        | CastingOption::Disguise(_)
        | CastingOption::DisguiseReduced { .. } => " face down",
        CastingOption::Fuse => " fused",
        CastingOption::Prototype { .. } => " prototyped",
        CastingOption::Miracle(_) => " for miracle",
        CastingOption::Madness(_) | CastingOption::MadnessPaying { .. } => " for madness",
        CastingOption::Foretell(_) => " for foretell",
        CastingOption::Blitz { .. } => " for blitz",
        CastingOption::Reduced { keyword, .. } => match keyword {
            vellum_engine::card::ReducingKeyword::Emerge => " for emerge",
            vellum_engine::card::ReducingKeyword::Harmonize => " with harmonize",
            vellum_engine::card::ReducingKeyword::Offering => " with offering",
        },
        CastingOption::Bestow { .. } => " bestowed",
        CastingOption::Disturb(_) => " for disturb",
        CastingOption::MoreThanMeetsTheEye(_) => " converted",
        CastingOption::FromExile => " from exile",
        CastingOption::Retrace => " with retrace",
        CastingOption::FromGraveyard { .. }
        | CastingOption::FromGraveyardExiled { .. }
        | CastingOption::FromGraveyardAlt { .. }
        | CastingOption::FromGraveyardAltExiled { .. } => " from the graveyard",
        CastingOption::Bargain => " bargained",
        CastingOption::Gift => " with the gift promised",
        CastingOption::Casualty(_) | CastingOption::CasualtyX { .. } => " with casualty",
        CastingOption::Evidence(_) => " with evidence collected",
        CastingOption::Teamwork(_) | CastingOption::TeamworkFlash(_) => " using teamwork",
        CastingOption::Additional { .. } | CastingOption::AdditionalForFlash { .. } => {
            " with its additional cost"
        }
        CastingOption::FlashUntilCleanup => " as though it had flash",
        CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => " with buyback",
        CastingOption::Entwine { .. } => " entwined",
        CastingOption::Multikicker(_) => " multikicked",
        CastingOption::Repeated(_) => " with an additional cost",
        CastingOption::Squad(_) | CastingOption::SquadCost(_) => " with squad",
        CastingOption::Conspire => " conspired",
        CastingOption::Aftermath => " with aftermath",
        CastingOption::Keyed { keyword, .. } | CastingOption::KeyedParts { keyword, .. } => {
            match keyword {
                vellum_engine::card::CostKeyword::Spectacle => " for spectacle",
                vellum_engine::card::CostKeyword::Surge => " for surge",
                vellum_engine::card::CostKeyword::WebSlinging => " with web-slinging",
                vellum_engine::card::CostKeyword::Sneak => " for sneak",
                vellum_engine::card::CostKeyword::JumpStart => " with jump-start",
                vellum_engine::card::CostKeyword::Mayhem => " with mayhem",
                vellum_engine::card::CostKeyword::Freerunning => " for freerunning",
                vellum_engine::card::CostKeyword::Prowl => " for prowl",
                vellum_engine::card::CostKeyword::BeamMeUp { .. } => " with beam me up",
            }
        }
    }
}
