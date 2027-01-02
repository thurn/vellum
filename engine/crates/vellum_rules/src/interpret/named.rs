//! A value a resolving spell or ability chooses, and the instructions after it that read
//! it: "Choose a card name, then target player mills a card. If a card with the chosen name
//! was milled this way, ...".
//!
//! The value is asked in the catalog prompt shape ([`crate::interpret::catalog`]), as a
//! permanent's choice as it enters is, and kept in the resolution's registers until it ends.
//! A question pauses the resolution, which runs again from its start with the answers given
//! so far, so the value is chosen again from the record each time.
//!
//! The instruction and the condition apply rules that other modules own: choosing a card
//! name (`vellum_kernel`'s table of names) and mill. A filter that compares names with an
//! object the resolution names ([`Filter::SameNameAs`]), or asks for such an object itself
//! ([`Filter::OneOf`]), for what is attached to one ([`Filter::AttachedTo`]) or to a player
//! ([`Filter::AttachedToPlayer`]), or for what is in a block with one ([`Filter::InCombatWith`]),
//! is read here too.
//!
//! Implements: none. It carries out rules that other modules implement.

use vellum_card::{
    Ability, Amount, ChosenKind, CombatSide, Filter, Governed, Objects, Players, Words, ZoneSet,
};
use vellum_card::{SharedQuality, StatValue, Subtypes};

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::interpret::catalog::card_type_passes;
use crate::interpret::{Outcome, Run, Scene, choices};
use crate::layout::Layout;
use crate::state::{AttackTarget, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::chosen::{ANOTHER, CARD_TYPES, ChosenValue};
use vellum_kernel::event::Event;
use vellum_kernel::filter::shares_one_of;
use vellum_kernel::memos::LinkKind;

mod shared;

/// [`Effect::ChooseValue`](vellum_card::Effect::ChooseValue): "[player] chooses a [kind]", as
/// the instruction is reached (see [CR 608.2d]): "If an effect of a spell or ability offers
/// any choices other than choices already made as part of casting the spell, activating the
/// ability, or otherwise putting the spell or ability on the stack, the player announces
/// these while applying the effect." With no such player nothing is chosen. With `among`,
/// only the card types that filter accepts are offered, as "choose artifact or enchantment"
/// says, or the names of the game's cards it accepts, with "another card" last
/// ([`card_kind_passes`]). The outcome is that something was done, acting on no object.
///
/// Out of line: a game without a card that chooses so never comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    kind: ChosenKind,
    among: Option<&'static Filter>,
) -> Result<Outcome<L>, Stop> {
    if kind == ChosenKind::CardName && among.is_none() && run.in_turn_order(player).nth(1).is_some()
    {
        return each_names_a_card(run, player);
    }
    let Some(player) = run.chooser(player) else {
        return Ok(Outcome::NOTHING);
    };
    // "Choose one of [players]" offers those players alone.
    let offered = if let Some(Filter::Whose(players)) = among {
        run.scene().players(**players)
    } else {
        run.game().state.players()
    };
    let (game, resolution) = run.resolving();
    let value = match among.filter(|among| !matches!(among, Filter::Whose(_))) {
        None if matches!(kind, ChosenKind::Player | ChosenKind::Opponent) => {
            match choices::player(game, resolution, player, (kind, offered), Bitboard::EMPTY)? {
                Some(value) => value,
                None => return Ok(Outcome::NOTHING),
            }
        }
        None if let ChosenKind::Number { min, max } = kind => {
            // A range too long to list is asked from zero, with its least number in the
            // prompt's count, and a lower answer is that least one.
            let prompt = Prompt::new(kind.purpose());
            let n = if usize::from(max) >= crate::decision::OPTIONS {
                let prompt = prompt.count(u16::from(min));
                let least = L::Count::from(min);
                (resolution.answer_range(game, player, prompt, L::Count::from(max))?).max(least)
            } else {
                let numbers = (min..=max).map(L::Count::from);
                choices::number(game, resolution, player, numbers, prompt)?
            };
            vellum_kernel::chosen::ChosenValue::Number(
                vellum_kernel::UnsignedNumber::to_u8_saturating(n),
            )
        }
        None => choices::catalog(game, resolution, player, kind, Bitboard::EMPTY)?,
        Some(&filter) => {
            let t = game.table;
            let types = kind == ChosenKind::CardType;
            let prompt = Prompt::new(if types {
                Purpose::CardType
            } else if kind == ChosenKind::CreatureType {
                kind.purpose()
            } else {
                Purpose::CardNameOfKind
            });
            let keep = |n| {
                if types {
                    card_type_passes(filter, CARD_TYPES[usize::from(n)].0)
                } else if kind == ChosenKind::CreatureType {
                    !is_excluded_type(t, filter, n)
                } else {
                    card_kind_passes(t, filter, n, player)
                }
            };
            choices::catalog_among(
                game,
                resolution,
                player,
                kind,
                prompt,
                Bitboard::EMPTY,
                keep,
            )?
        }
    };
    game.sink.note(Event::ValueChosen { player, value });
    run.remember_chosen(value);
    if kind == ChosenKind::CardName {
        run.note_named(player, value);
    }
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// [`Effect::LinkChosen`](vellum_card::Effect::LinkChosen): the source remembers what this
/// resolution chose, as a permanent remembers a value chosen as it entered, so that its other
/// abilities read it (see CR 607.2). A source that has left the battlefield is a new object
/// (see CR 400.7), so that object keeps nothing. A card name is kept with the source's last-known
/// information, where another ability of it is still to resolve and may read it.
///
/// Out of line: a game without a card that links so never comes here.
#[cold]
#[inline(never)]
pub(crate) fn link_chosen<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    if let (Some(source), Some(value)) = (run.scene().subject.of.source, run.chosen_value()) {
        // A phased-out source is still the same object (see CR 702.26d).
        if run.state().is_current(source) {
            run.game().state.link_chosen(source.slot, value)?;
        } else {
            run.game().state.keep_name_chosen(source, value)?;
        }
    }
    Ok(Outcome::NOTHING)
}

/// Whether `filter`, "other than [creature type]", leaves out the creature type numbered `n`
/// (see [CR 205.3m]): "Creatures and kindreds share their lists of subtypes; these subtypes
/// are called creature types." A type no card of the game names has no number, and is offered
/// only as "another creature type", which stands for none in particular.
///
/// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
fn is_excluded_type(t: &GameTable, filter: Filter, n: u16) -> bool {
    let Filter::Not(&Filter::SubtypeWord(word)) = filter else {
        return false;
    };
    let excluded = t.subtypes().of(Subtypes::NONE.with(word.printed()));
    u8::try_from(n).is_ok_and(|n| n != ANOTHER && excluded.has_creature_type(n))
}

/// "Each player chooses a card name": each in turn order from the active player, knowing the names
/// chosen before theirs ([CR 101.4]): "If multiple players would make choices and/or take actions
/// at the same time, the active player (the player whose turn it is) makes any choices required,
/// then the next player in turn order (usually the player seated to the active player's left)
/// makes any choices required".
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
fn each_names_a_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let kind = ChosenKind::CardName;
        let value = choices::catalog(game, resolution, player, kind, Bitboard::EMPTY)?;
        game.sink.note(Event::ValueChosen { player, value });
        run.note_named(player, value);
    }
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// Whether candidate `n` of a card name ([`vellum_kernel::chosen::ChosenValue::candidates`]) is the name of a card
/// `filter` accepts, read of the card as it is printed: a name is a card's in the Oracle card
/// reference (see [CR 201.4]): "If an effect instructs a player to choose a card name, the
/// player must choose the name of a card in the Oracle card reference." A card with two
/// faces passes when either face does. "Another card" ([`ANOTHER`]) stands for names no card
/// of the game has, among which are names of every kind, so it always passes.
///
/// [CR 201.4]: https://yawgatog.com/resources/magic-rules/#R2014
pub(crate) fn card_kind_passes(t: &GameTable, filter: Filter, n: u16, player: Seat) -> bool {
    let Some(place) = vellum_kernel::chosen::name_place(n) else {
        return true;
    };
    t.chosen_face(place).is_some_and(|face| {
        crate::filter::matches_cast_face(&filter, face, player, &Words::NONE, 0)
    })
}

impl<L: Layout> Scene<'_, L> {
    /// The card name chosen earlier in this resolution, if one was.
    pub(crate) fn chosen_card_name(&self) -> Option<&'static str> {
        (self.registers.chosen).and_then(|value| value.card_name(self.t))
    }

    /// [`Condition::HasChosenName`](vellum_card::Condition::HasChosenName): whether one of the
    /// objects `names` names has the card name chosen earlier in this resolution (see
    /// [CR 201.2a]): "Two or more objects have the same name if they have at least one name in
    /// common". A milled card is read where it went if that zone is public (see [CR 701.17c]):
    /// "An effect that refers to a milled card can find that card in the zone it moved to from
    /// the library, as long as that zone is a public zone." The card an effect is being done for
    /// ([`Objects::Each`]) is also read while it is still in a library: a search found it and left
    /// it there, as Sphinx Ambassador's does. So is the card a reveal stopped at
    /// ([`Objects::LastOfThose`]), which every player has seen, as Tunnel Vision's is. "Another
    /// card" is no card's name.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    /// [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c
    #[cold]
    #[inline(never)]
    pub(crate) fn has_chosen_name(&self, names: Objects) -> bool {
        let Some(name) = self
            .registers
            .chosen
            .and_then(|value| value.card_name(self.t))
        else {
            return false;
        };
        self.objects(names).any(|slot| {
            let zone = self.s.object(slot).zone();
            let revealed = matches!(
                names,
                Objects::Each | Objects::LastOfThose | Objects::GotCounters
            );
            (zone.is_public() || revealed && zone == Zone::Library)
                && self.s.copiable(slot).has_name(self.t, name)
        })
    }

    /// [`Objects::RevealedAsNamed`]: the cards revealed in this resolution, while each is the object
    /// it was (see CR 400.7), that have a name the player who revealed them chose in it. A card
    /// with two names has both (see CR 201.2a).
    #[cold]
    #[inline(never)]
    pub(crate) fn revealed_as_named(&self) -> Bitboard<L::Slot> {
        let mut found = Bitboard::EMPTY;
        for &(player, card) in &self.registers.revealed {
            let as_named = |&(chooser, value): &(Seat, ChosenValue<L>)| {
                chooser == player
                    && value
                        .card_name(self.t)
                        .is_some_and(|name| self.s.has_name(self.t, card.slot, name))
            };
            if self.s.is_current(card) && self.registers.named.iter().any(as_named) {
                found.insert(card.slot);
            }
        }
        found
    }

    /// For [`Objects::RevealedAsNamed`] in a game with shared zones, each matching card paired
    /// with the player who revealed and named it. When both players reveal and name the same
    /// ownerless card, the first player in [`Registers::revealed`] order appears first.
    #[cold]
    #[inline(never)]
    pub(crate) fn revealed_as_named_by(&self) -> Vec<(Seat, L::Slot)> {
        let mut found = Vec::new();
        for &(player, card) in &self.registers.revealed {
            let as_named = |&(chooser, value): &(Seat, ChosenValue<L>)| {
                chooser == player
                    && value
                        .card_name(self.t)
                        .is_some_and(|name| self.s.has_name(self.t, card.slot, name))
            };
            if self.s.is_current(card)
                && self.registers.named.iter().any(as_named)
                && !found.iter().any(|&(_, slot)| slot == card.slot)
            {
                found.push((player, card.slot));
            }
        }
        found
    }

    /// The members of `objects` that pass `filter`, which compares names with objects the
    /// resolution names ([`Filter::SameNameAs`]), asks for one of those objects
    /// ([`Filter::OneOf`]), reads a chosen value ([`Filter::Chosen`]),
    /// asks what saddled the source ([`Filter::CrewedOrSaddledThisThisTurn`]) or compares with an
    /// amount or the source's power ([`StatValue::SourcePower`]); its other parts are read as [`Scene::passing`] reads any
    /// filter. Out of line: only a game with a card that reads one of these comes here.
    #[cold]
    #[inline(never)]
    pub(crate) fn passing_by_name(
        &self,
        objects: Bitboard<L::Slot>,
        filter: Filter,
    ) -> Bitboard<L::Slot> {
        let words = self.words();
        objects.filter(|slot| self.passes_by_name(filter, slot, &words))
    }

    /// Whether the permanent in `slot` is attached to one of `hosts`. For the object the ability
    /// triggered on or carried into a delayed ability, also whether it was attached as that object left the battlefield (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." Arna Kennerüd, Skycaptain still copies the Equipment of an attacker that died
    /// before her ability resolved.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn is_attached_to(&self, hosts: Objects, slot: L::Slot) -> bool {
        (self.s.object(slot).attached_to()).is_some_and(|host| self.objects(hosts).contains(host))
            || matches!(hosts, Objects::TriggeredOn | Objects::Carried)
                && self
                    .departed(hosts)
                    .is_some_and(|host| self.s.linked(LinkKind::WasAttachedTo, host).contains(slot))
    }

    /// Whether the permanent in `slot` attacks what one of `others` attacks now. One that has
    /// left the battlefield or combat attacks nothing.
    fn is_attacking_same_as(&self, others: Objects, slot: L::Slot) -> bool {
        let same = |other: crate::state::ObjectRef<L>| {
            self.s.is_current(other) && self.s.attack_the_same(slot, other.slot)
        };
        if others == Objects::This {
            self.subject.of.source.is_some_and(same)
        } else if others == Objects::TriggeredOn {
            self.subject.info.object.is_some_and(same)
        } else {
            self.objects(others)
                .any(|other| same(self.s.object_ref(other)))
        }
    }

    /// Whether the permanent in `slot` is on `side` of a block with one of `others`. The source
    /// of the ability, and the object it triggered on, are read as they last were once they have
    /// left the battlefield (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses
    /// the object's last known information." Abu Ja'far's ability triggers as it dies, and still
    /// finds what blocked it.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn is_in_combat_with(&self, side: CombatSide, others: Objects, slot: L::Slot) -> bool {
        let this = self.s.object_ref(slot);
        let with = |other| self.s.in_combat_with(this, side, other);
        if others == Objects::This {
            self.subject.of.source.is_some_and(with)
        } else if others == Objects::TriggeredOn {
            self.subject.info.object.is_some_and(with)
        } else {
            self.objects(others)
                .any(|other| with(self.s.object_ref(other)))
        }
    }

    /// Whether the card in `slot` is in a graveyard and what is resolving is a spell whose effects
    /// count it as a card named `name` ([`Governed::CountedAsNamedBySpell`]). A card that has lost
    /// its abilities there says nothing. A copy of a spell has the spell's name (see CR 707.2).
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads what the printed card in the graveyard says"
    )]
    fn counts_as_named(&self, slot: L::Slot, name: &str) -> bool {
        if self.costs.is_none()
            || !self.t.can(Capability::CountsAsNamed)
            || self.s.object(slot).zone() != Zone::Graveyard
            || self.s.lost_abilities_in_graveyard(self.t, slot)
        {
            return false;
        }
        let of = &self.subject.of;
        let spell = self.t.def(of.card).face_name(of.face);
        let says = |ability: &Ability| {
            ability.zones() == ZoneSet::GRAVEYARD
                && ability.rule().is_some_and(|rule| {
                    matches!(rule.what, Governed::CountedAsNamedBySpell { counted_as, by_spell }
                        if counted_as == name && by_spell == spell)
                })
        };
        (self.s.card_def(self.t, slot)).is_some_and(|def| def.front().abilities.iter().any(says))
    }

    fn passes_by_name(&self, filter: Filter, slot: L::Slot, words: &Words) -> bool {
        match filter {
            Filter::SameNameAs(others) => self.shares_a_name(slot, *others),
            Filter::SameNameAsSplicedOnto(spells) => self.is_named_as_spliced(slot, *spells),
            Filter::OneOf(objects) => self.objects(*objects).contains(slot),
            Filter::Past(fact) => self.passes_history(fact, slot, words),
            Filter::DealtDamageByMatchingThisTurn(_) if filter.is_dealt_damage_by_target() => {
                self.is_damaged_by_target(slot)
            }
            Filter::CreatedWithThis => {
                self.s.object(slot).is_token()
                    && self
                        .objects(Objects::PutOntoBattlefieldWithThis)
                        .contains(slot)
            }
            Filter::SharesCardTypeWith(others) => {
                let x = u32::from(self.types_among(*others).0);
                filter.matches_x(self.s, self.t, slot, self.you(), words, x)
            }
            Filter::SharesOneOf(qualities, others) => {
                qualities.contains(&SharedQuality::PermanentType)
                    && self.shares_a_permanent_type(slot, *others)
                    || qualities.contains(&SharedQuality::ManaCouldProduce)
                        && self.shares_a_type_of_mana(slot, *others)
                    || self.shares_departed_size(slot, qualities, *others)
                    || shares_one_of(self.s, self.t, slot, qualities, self.objects(*others))
            }
            Filter::SharesCreatureTypeWithObjects(others) => {
                self.shares_creature_type(slot, *others)
            }
            Filter::SharesColorWithObjects(others) => self.shares_a_color(slot, *others),
            Filter::CouldBeTargetedBy(spells) => {
                crate::objects::copy::could_target(self, *spells, slot)
            }
            Filter::CouldEnchant(hosts) => {
                // "It", once it has left, is what it last was (see CR 608.2h).
                if let Some(left) = self.departed_permanent(*hosts)
                    && let Some(row) = self.s.last_known(left)
                {
                    let host = (left.slot, row);
                    let (s, t) = (self.s, self.t);
                    return crate::replacement::could_have_enchanted(s, t, self.you(), slot, host);
                }
                let hosts = self.objects(*hosts);
                crate::replacement::could_enchant(self.s, self.t, self.you(), slot, hosts)
            }
            Filter::EnchantableByAll(auras) => {
                let host = Bitboard::single(slot);
                !self.objects(*auras).any(|aura| {
                    !crate::replacement::could_enchant(self.s, self.t, self.you(), aura, host)
                })
            }
            Filter::AttachedTo(objects) => self.is_attached_to(*objects, slot),
            Filter::AttachedToPlayer(players) => (self.s.object(slot).enchanted_player())
                .is_some_and(|host| self.players(*players).contains(host)),
            // "Attacking that player": a creature attacking a planeswalker or a battle attacks no
            // player (see CR 508.1b).
            Filter::AttackingPlayer(
                &players @ (Players::ThatPlayer
                | Players::DefendingPlayer
                | Players::MostLife
                | Players::NotedInDraft(_)),
            ) => {
                matches!(self.s.object(slot).attack_target(), Some(AttackTarget::Player(attacked))
                    if self.players(players).contains(attacked))
            }
            Filter::InCombatWith(side, objects) => self.is_in_combat_with(side, *objects, slot),
            Filter::AttackingSameAs(objects) => self.is_attacking_same_as(*objects, slot),
            // "It" is the ability's source, even one that has left (see CR 113.7a).
            Filter::CrewedOrSaddledThisThisTurn | Filter::CrewedThisThisTurn => {
                self.subject.of.source.is_some_and(|mount| {
                    let x = crate::filter::object_as_x(mount);
                    filter.matches_x(self.s, self.t, slot, self.you(), words, x)
                })
            }
            Filter::Chosen(ChosenKind::CardName) => self.has_the_chosen_name(slot),
            // Another value is compared as X ([`ChosenValue::x`]): the one this resolution
            // chose, else the one its source chose as it entered.
            Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Whose(vellum_card::Players::Chosen)
            | Filter::Owned(vellum_card::Players::Chosen) => filter.matches_x(
                self.s,
                self.t,
                slot,
                self.you(),
                words,
                self.chosen_x(filter),
            ),
            Filter::Whose(
                &players @ (Players::DealtCombatDamageByThisThisTurn
                | Players::DefendingPlayer
                | Players::ControllerOf(_)),
            ) => self.players(players).contains(self.s.controller(slot)),
            Filter::Owned(
                &players @ (Players::DefendingPlayer | Players::Target(_) | Players::ThatPlayer),
            ) => (self.s.object(slot).owner())
                .is_some_and(|owner| self.players(players).contains(owner)),
            // The amount is evaluated here, for the resolving ability, and compared as X is.
            // See CR 107.1b: "If a calculation or comparison needs to use a negative value, it does
            // so.", as the greatest power among cards is one if all have negative power.
            // The source's power is such an amount, its last known one once it has left (see
            // CR 608.2h).
            Filter::Stat {
                stat,
                cmp,
                value: value @ (StatValue::Amount(_) | StatValue::SourcePower),
            } => self
                .value(if let StatValue::Amount(amount) = value {
                    *amount
                } else {
                    Amount::Power(Objects::This)
                })
                .is_ok_and(|limit| match u32::try_from(limit) {
                    Ok(x) => filter.matches_x(self.s, self.t, slot, self.you(), words, x),
                    Err(_) => cmp.holds_wide(self.s.filter_stat(self.t, slot, stat), limit),
                }),
            Filter::Named(name) if self.counts_as_named(slot, name) => true,
            Filter::Not(filter) => !self.passes_by_name(*filter, slot, words),
            Filter::All(filters) => filters.iter().all(|&f| self.passes_by_name(f, slot, words)),
            Filter::AnyOf(filters) => filters.iter().any(|&f| self.passes_by_name(f, slot, words)),
            other @ (Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::Keywords(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::CastThisTurnByYou
            | Filter::RepresentedByCard
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::ControlledByDealtCombatDamageBy { .. }
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft(_)
            | Filter::LastCardDrawnThisTurn
            | Filter::TargetedByAbilityOf(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Stickered(_)
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::SharesLandTypeWith(_)
            | Filter::Unpaired
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasCumulativeUpkeep
            | Filter::HasSuspend
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::HasRampage
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::Targets { .. }
            | Filter::InZone(_)
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked) => other.matches_x(
                self.s,
                self.t,
                slot,
                self.you(),
                words,
                vellum_kernel::UnsignedNumber::to_u32_saturating(self.x_value()),
            ),
        }
    }

    /// The value of X for `filter`, which reads a chosen value (see [CR 607.2d]): the value of
    /// its kind this resolution chose ([`vellum_card::Effect::ChooseValue`]), else the one the
    /// resolution's source chose as it entered, even one that has left ([`State::chosen_by`]).
    /// Zero, which nothing passes, without one.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    pub(crate) fn chosen_x(&self, filter: Filter) -> u32 {
        let kind = match filter.chosen_kind() {
            Some(ChosenKind::Opponent) | None => ChosenKind::Player,
            Some(kind) => kind,
        };
        let chosen = if kind == ChosenKind::LandType {
            self.registers.land_type
        } else {
            self.registers.chosen
        };
        match chosen.filter(|value| value.kind() == kind) {
            Some(value) => match value.player() {
                Some(seat) if !self.s.players().contains(seat) => 0,
                _ => value.x(),
            },
            None => (self.subject.of.source).map_or(0, |source| {
                self.s
                    .chosen_x_by(self.t, source, Some(self.subject.of.card), &filter)
            }),
        }
    }

    /// Whether the object in `slot` has the card name chosen earlier in this resolution
    /// ([`Filter::Chosen`] of [`ChosenKind::CardName`]; see [CR 201.2a]): "Two or more objects have the same name if
    /// they have at least one name in common". "Another card" is no card's name.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    fn has_the_chosen_name(&self, slot: L::Slot) -> bool {
        (self.registers.chosen)
            .and_then(|value| value.card_name(self.t))
            .is_some_and(|name| self.s.has_name(self.t, slot, name))
    }
}

/// Whether `filter`, or a filter it is made of, asks for a card with a given name.
#[cold]
#[inline(never)]
pub(super) fn looks_for_a_name(filter: &Filter) -> bool {
    if let Filter::Not(part) = filter {
        looks_for_a_name(part)
    } else if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        parts.iter().any(looks_for_a_name)
    } else {
        matches!(filter, Filter::Named(_))
    }
}
