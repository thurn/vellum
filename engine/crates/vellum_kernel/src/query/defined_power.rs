//! Abilities that define or set power and toughness off the battlefield.
//!
//! Implements: CR 604.3
//!
//! A characteristic-defining ability works in every zone ([CR 604.3]): "Characteristic-defining
//! abilities function in all zones. They also function outside the game and before the game
//! begins." On the battlefield the layers apply it in layer 7a (`vellum_rules`' `layers`). A
//! card in a graveyard, hand, library or exile, or a spell on the stack, has no layer results,
//! so a read of its power or toughness evaluates the ability here: Tarmogoyf in a graveyard
//! counts the card types among cards in all graveyards, itself included.
//!
//! The card table admits a "power is equal to [amount]" only as a characteristic-defining
//! ability (`static_ability::read_amounts`), and only amounts the layers can read as they
//! apply, so this module evaluates exactly those. A game with no such card pays one test of
//! [`Capability::DefinesPt`] for each read off the battlefield.
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::mana::devotion_symbols;
use vellum_card::{Amount, Filter, Modification, Objects, Players, Stat, Types, Words, Zone};

use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::player_set::PlayerSet;
use crate::state::{ObjectRef, State, ZoneKey};
use crate::static_ability::{GraveyardScope, HandScope, exiled_you_own, graveyard_cards};
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The power and toughness of the object in `slot`, which is not a permanent: its
    /// copiable values ([`State::copiable_pt`]), then what its characteristic-defining
    /// abilities define (see [CR 613.4a]): "Layer 7a: Effects from characteristic-defining
    /// abilities that define power and/or toughness are applied." The effects that reach other
    /// zones change no power, but the object's own static ability may set its base values
    /// in layer 7b. One test while no card of the game has either kind of ability.
    ///
    /// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
    #[inline]
    pub(crate) fn pt_elsewhere(&self, t: &GameTable, slot: L::Slot) -> (L::Pt, L::Pt) {
        if t.can(Capability::DefinesPt) {
            self.trace_pt(t, slot, |_, _, _| {})
        } else {
            let (power, toughness) = self.copiable_pt(t, slot);
            (L::Pt::from(power), L::Pt::from(toughness))
        }
    }

    /// [`State::pt_elsewhere`] in a game with a card that defines its power. Out of line: a
    /// game comes here only with such a card in it.
    #[cold]
    #[inline(never)]
    pub fn trace_pt(
        &self,
        t: &GameTable,
        slot: L::Slot,
        record: impl FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let defined =
            |amount: &Amount, you, words: &Words| self.defined(t, slot, amount, you, words);
        self.trace_pt_by(t, slot, defined, record)
    }

    /// [`State::trace_pt`] with each amount read by `defined`, for the object's owner through
    /// its text changes: the layers read the battlefield as they have left it so far.
    fn trace_pt_by(
        &self,
        t: &GameTable,
        slot: L::Slot,
        defined: impl Fn(&Amount, Option<Seat>, &Words) -> usize,
        mut record: impl FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let (power, toughness) = self.copiable_pt(t, slot);
        let (mut power, mut toughness) = (L::Pt::from(power), L::Pt::from(toughness));
        let values = self.copiable(slot);
        let omits_definitions = values.omits_pt_definitions(t);
        let self_static = values.facts(t).has_off_battlefield_static();
        if omits_definitions && !self_static {
            return (power, toughness);
        }
        // see CR 108.4a: "If anything asks for the controller of a card that doesn't have one
        // (because it's not a permanent or spell), use its owner instead." A card in a shared
        // library or graveyard has no owner, so any count that depends on "you" is zero.
        let you = self.controller_or_owner(slot);
        let words = self.words_of(slot);
        let number = |amount: &Amount| {
            use crate::layout::Number as _;
            L::Pt::saturating_from_usize(defined(amount, you, &words))
        };
        for ability in values.face(t).abilities {
            let Some(spec) = ability.layer() else {
                continue;
            };
            // The table admits layer 7a definitions only on the object itself.
            if spec.condition.is_some() || omits_definitions {
                continue;
            }
            for modification in spec.modifications {
                match *modification {
                    Modification::DefinePt {
                        power: p,
                        toughness: tough,
                    } => {
                        if let Some(p) = p {
                            power = number(p);
                        }
                        if let Some(tough) = tough {
                            toughness = number(tough);
                        }
                        record(vellum_card::Layer::PtDefining, power, toughness);
                    }
                    Modification::Control
                    | Modification::AddTypes(_)
                    | Modification::AddSupertypes(_)
                    | Modification::RemoveTypes(_)
                    | Modification::SetTypes(_)
                    | Modification::AddSubtypeWord(_)
                    | Modification::SetSubtypeWord(_)
                    | Modification::SetLandTypeWords(_)
                    | Modification::AddKeywords(_)
                    | Modification::Grant(_)
                    | Modification::ModifyPt(..)
                    | Modification::ModifyPtLarge(..)
                    | Modification::MultiplyPt { .. }
                    | Modification::ModifyPtBy { .. }
                    | Modification::LoseAllAbilities
                    | Modification::LoseLandTypes
                    | Modification::LoseAbility(_)
                    | Modification::LoseKeywords(_)
                    | Modification::CantHaveKeywords(_)
                    | Modification::SetColorWords(_)
                    | Modification::AddColorWords(_)
                    | Modification::Chosen { .. }
                    | Modification::SetBasePt(..)
                    | Modification::SwitchPt
                    | Modification::AddProtection(_)
                    | Modification::GrantEscape
                    | Modification::GrantRetrace
                    | Modification::GrantDredge(_)
                    | Modification::GrantMayhem
                    | Modification::AddEveryBasicLandType
                    | Modification::GrantFlashback { .. }
                    | Modification::SetName(_)
                    | Modification::ControlBy(_)
                    | Modification::SetBasePower(_)
                    | Modification::SetBaseToughness(_)
                    | Modification::AddEveryCreatureType
                    | Modification::GrantOthers
                    | Modification::Lend(_) => {}
                }
            }
        }
        if self_static {
            // See CR 613.4b: "Layer 7b: Effects that set power and/or toughness to a specific
            // number or value are applied." Base values apply after layer 7a.
            for modification in super::zone_characteristics::self_static_parts(values, t) {
                if let Modification::SetBasePt(p, tough) = modification {
                    (power, toughness) = (number(p), number(tough));
                    record(vellum_card::Layer::PtSetting, power, toughness);
                }
            }
        }
        (power, toughness)
    }

    /// The value of `amount`, which a static ability of the object in `slot`, off the
    /// battlefield, reads of that object for `you`, its owner (or `None` in a shared library or graveyard),
    /// through `words`, its text changes: the amounts `static_ability::read_amounts` admits.
    /// A count of permanents reads their layer results, as they stand.
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    fn defined(
        &self,
        t: &GameTable,
        slot: L::Slot,
        amount: &Amount,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        match *amount {
            Amount::Fixed(n) => usize::from(n),
            // Card factors are `u8` and battlefield counts fit in `u16`, so `usize` cannot overflow.
            Amount::Times(n, amount) => usize::from(n) * self.defined(t, slot, amount, you, words),
            Amount::Plus(n, amount) => self.defined(t, slot, amount, you, words) + usize::from(n),
            Amount::Sum(a, b) => {
                self.defined(t, slot, a, you, words) + self.defined(t, slot, b, you, words)
            }
            Amount::DividedBy { of, by } => self.defined(t, slot, of, you, words) / usize::from(by),
            Amount::Half { of, round_up } => {
                let whole = self.defined(t, slot, of, you, words);
                if round_up {
                    whole.div_ceil(2)
                } else {
                    whole / 2
                }
            }
            Amount::AtMost(most, amount) => {
                (self.defined(t, slot, amount, you, words)).min(usize::from(most))
            }
            // "Its mana value" and "its creature types", of the object with the ability.
            Amount::ManaValue(Objects::Those) => {
                usize::try_from(self.mana_value(t, slot)).unwrap_or(usize::MAX)
            }
            Amount::CreatureTypesOf(Objects::Those) => {
                (self.copiable(slot).subtypes(t)).creature_type_count(t.subtypes())
            }
            // Off the battlefield the object is no permanent, so "other" leaves none out.
            Amount::Count(
                &(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }
                | Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })),
            ) => self
                .permanents_passing(t, filter, you, words)
                .map(|slot| usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
                .fold(0, usize::saturating_add),
            Amount::Distinct(
                vellum_card::Quality::Color,
                &Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
            ) => {
                let colors = self
                    .permanents_passing(t, filter, you, words)
                    .fold(vellum_card::Colors::NONE, |colors, permanent| {
                        colors.union(self.colors(t, permanent))
                    });
                colors.0.count_ones() as usize
            }
            Amount::Counters(
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
                kind,
            ) => self
                .permanents_passing(t, filter, you, words)
                .map(|permanent| self.counters_on_each(permanent, kind))
                .fold(0, usize::saturating_add),
            // Off the battlefield, every permanent is another one.
            Amount::Greatest(
                Stat::ManaValue,
                &(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }
                | Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })),
            ) => {
                let greatest = self
                    .permanents_passing(t, filter, you, words)
                    .map(|permanent| self.mana_value(t, permanent))
                    .max();
                usize::try_from(greatest.unwrap_or(0)).unwrap_or(usize::MAX)
            }
            Amount::Count(objects) if exiled_you_own(objects) => self.cards_owned_in_exile(you),
            // Its owner's hand counts the card itself while it is there. Only a permanent has
            // chosen a player.
            Amount::Count(objects) if let Some(scope) = HandScope::of(objects) => {
                self.cards_in_hand_scope(scope, you, None)
            }
            Amount::Count(objects) => {
                let (scope, filter) =
                    graveyard_cards(objects).expect("card table checks graveyard amounts");
                self.graveyard_cards_passing(t, scope, you, filter, words)
            }
            Amount::Distinct(vellum_card::Quality::CardType, objects) => self
                .card_types_in_graveyard_scope(
                    t,
                    GraveyardScope::of(objects).expect("card table checks graveyard amounts"),
                    you,
                ),
            // "Your life total": a card off the battlefield reads its owner's, and 0 with none
            // or below 0 (see CR 107.1b: "If a calculation that would determine the result of
            // an effect yields a negative number, zero is used instead").
            Amount::Life(Players::You) => {
                use crate::layout::Number as _;
                you.map_or(0, |you| {
                    usize::try_from(self.player(you).life().to_i64()).unwrap_or(0)
                })
            }
            // "The life you've lost this turn": a card off the battlefield reads its owner's,
            // and 0 with none.
            Amount::Tally(players, tally, span) => you.map_or(0, |you| {
                usize::try_from(self.tally_for(t, you, players, tally, span)).unwrap_or(0)
            }),
            Amount::Power(Objects::ExiledWithThis) => self.exiled_power(t, self.object_ref(slot)),
            Amount::Distinct(vellum_card::Quality::Color, Objects::ExiledWithThis) => {
                self.exiled_colors_count(t, self.object_ref(slot))
            }
            // An X/X token's X lasts as long as the permanent (`Ability::sized_by_x`): off the
            // battlefield, until it ceases to exist, it has none.
            Amount::X => 0,
            // see CR 700.5: "A player's devotion to [color] is equal to the number of mana symbols
            // of that color among the mana costs of permanents that player controls." Daxos,
            // Blessed by the Sun in a hand reads its owner's devotion to white. A card in a
            // shared zone has no owner, so no player's devotion.
            Amount::Devotion {
                players: Players::You,
                colors,
            } => you.map_or(0, |you| self.devotion_of(t, you, colors)),
            Amount::ThatMany
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::Blockers { .. }
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::ManaValue(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::CrewersThisTurn
            | Amount::Difference(..)
            | Amount::ColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentOnEntrants
            | Amount::ManaSpent(_)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_) => unreachable!(
                "the card table refuses an amount a characteristic-defining ability cannot read"
            ),
        }
    }

    /// The permanents that pass `filter`, read for `you` through `words`, by their layer
    /// results as they stand: none for a filter that asks about "you" when a card in a shared
    /// zone, which has no owner, asks.
    fn permanents_passing<'a>(
        &'a self,
        t: &'a GameTable,
        filter: Filter,
        you: Option<Seat>,
        words: &'a Words,
    ) -> impl Iterator<Item = L::Slot> + 'a {
        let you = you.or_else(|| (!depends_on_you(filter)).then_some(Seat::P0));
        (self.battlefield().iter().copied())
            .filter(move |&slot| you.is_some_and(|you| filter.matches(self, t, slot, you, words)))
    }

    /// The counters of `kind` on the permanent in `slot`, those of each token of a stack
    /// counted.
    pub fn counters_on_each(&self, slot: L::Slot, kind: vellum_card::CounterKind) -> usize {
        use crate::layout::Number as _;
        let counters = usize::try_from(self.counters_of(slot, kind).to_i64()).unwrap_or(0);
        counters.saturating_mul(usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
    }

    /// The devotion of `you` to `colors` (see CR 700.5): the symbols of those colors in the
    /// mana costs of the permanents `you` control, each cost after copy effects, each token
    /// of a stack counted.
    #[cold]
    #[inline(never)]
    pub fn devotion_of(&self, t: &GameTable, you: Seat, colors: vellum_card::Colors) -> usize {
        (self.battlefield().iter())
            .filter(|&&slot| self.controller(slot) == you)
            .map(|&slot| {
                let symbols = devotion_symbols(self.copiable(slot).mana_cost(t), colors);
                let each = usize::try_from(symbols).unwrap_or(usize::MAX);
                each.saturating_mul(usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
            })
            .fold(0, usize::saturating_add)
    }

    /// The number of cards `you` own in exile, those exiled face down included, and none for a
    /// card in a shared zone, which has no owner. A token or a copy of a card there is not a card
    /// (see [CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_owned_in_exile(&self, you: Option<Seat>) -> usize {
        you.map_or(0, |you| {
            (self.zone(ZoneKey::Of(you, Zone::Exile)).iter())
                .filter(|&slot| {
                    let object = self.object(slot);
                    object.owner() == Some(you)
                        && !object.is_token()
                        && !object.flags().has(Flag::Copy)
                })
                .count()
        })
    }

    /// The number of cards in exile, whoever owns them, those exiled face down included. A token
    /// or a copy of a card there is not a card (see [CR 111.6]): "A token isn't a card".
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_in_exile(&self) -> usize {
        self.in_zone(Zone::Exile)
            .iter()
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token() && !object.flags().has(Flag::Copy)
            })
            .count()
    }

    /// The number of cards in the hands `scope` names for `you`, the controller of the ability or
    /// the owner of its card off the battlefield, where `chosen` is the player its permanent chose.
    /// Nobody's cards for a player who isn't there.
    #[cold]
    #[inline(never)]
    pub fn cards_in_hand_scope(
        &self,
        scope: HandScope,
        you: Option<Seat>,
        chosen: Option<Seat>,
    ) -> usize {
        let players = match scope {
            HandScope::All => self.players(),
            HandScope::Controller => you.map_or(PlayerSet::NOBODY, PlayerSet::only),
            HandScope::Opponents => you.map_or(PlayerSet::NOBODY, |you| self.opponents_of(you)),
            HandScope::Chosen => chosen.map_or(PlayerSet::NOBODY, PlayerSet::only),
        };
        (players.in_seat_order())
            .map(|seat| usize::try_from(self.hand_size(seat)).unwrap_or(usize::MAX))
            .fold(0, usize::saturating_add)
    }

    /// The players whose graveyards `scope` names for `you`, the controller of the ability or
    /// the owner of its card off the battlefield. Nobody's without one, and a shared graveyard,
    /// which is every player's, once.
    fn graveyard_owners(&self, scope: GraveyardScope, you: Option<Seat>) -> PlayerSet {
        match scope {
            GraveyardScope::All => self.zone_owners(Zone::Graveyard),
            GraveyardScope::Controller => you.map_or(PlayerSet::NOBODY, PlayerSet::only),
            GraveyardScope::Opponents => {
                you.map_or(PlayerSet::NOBODY, |you| self.opponents_of(you))
            }
        }
    }

    /// Counts cards in the named graveyards, counting a shared graveyard once.
    /// The ordered piles give the count by length. Only objects in the shared slot pool
    /// can be temporary noncards (see [CR 111.6]: "A token isn't a card").
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_in_graveyard_scope(&self, scope: GraveyardScope, you: Option<Seat>) -> usize {
        let piles = self.graveyard_owners(scope, you);
        let len: usize = piles
            .in_seat_order()
            .map(|seat| self.graveyard(seat).len())
            .sum();
        if len == 0 {
            return 0;
        }
        let noncards: usize = piles
            .in_seat_order()
            .map(|seat| {
                let pool = self.zone(ZoneKey::Of(seat, Zone::Graveyard)) & L::TOKEN_POOL;
                pool.iter()
                    .filter(|&slot| {
                        let object = self.object(slot);
                        object.is_token() || object.flags().has(Flag::Copy)
                    })
                    .count()
            })
            .sum();
        len - noncards
    }

    /// The number of distinct card types across all graveyards.
    pub fn card_types_in_graveyards(&self, t: &GameTable) -> usize {
        self.card_types_in_graveyard_scope(t, GraveyardScope::All, None)
    }

    /// The cards in the named graveyards that pass `filter`, one built only from card types,
    /// supertypes and subtypes ([`crate::static_ability::reads_printed`]), its subtype words
    /// read through `words`. See [CR 111.6]: "A token isn't a card". Like the distinct-type
    /// count, this uses the cards' own type lines and abilities while the layers are being
    /// recomputed.
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn graveyard_cards_passing(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
        filter: Filter,
        words: &Words,
    ) -> usize {
        if matches!(filter, Filter::Any) {
            return self.cards_in_graveyard_scope(scope, you);
        }
        let piles = self.graveyard_owners(scope, you);
        piles
            .in_seat_order()
            .map(|seat| {
                let cards = self.graveyard(seat).iter().filter(|&&slot| {
                    let object = self.object(slot);
                    !object.is_token()
                        && !object.flags().has(Flag::Copy)
                        && self.passes_printed(t, slot, filter, words)
                });
                cards.count()
            })
            .sum()
    }

    /// Whether the card in `slot`, in a graveyard, passes `filter`, one that asks only for
    /// card types, supertypes and subtypes, by its own type line.
    fn passes_printed(&self, t: &GameTable, slot: L::Slot, filter: Filter, words: &Words) -> bool {
        if let Filter::Types(types) = filter {
            self.types_without_reach(t, slot).intersects(types)
        } else if let Filter::Supertypes(supertypes) = filter {
            self.copiable(slot).supertypes(t).intersects(supertypes)
        } else if let Filter::SubtypeWord(word) = filter {
            self.has_subtype_without_reach(t, slot, word.read(words))
        } else if let Filter::Not(filter) = filter {
            !self.passes_printed(t, slot, *filter, words)
        } else if let Filter::All(filters) = filter {
            (filters.iter()).all(|&filter| self.passes_printed(t, slot, filter, words))
        } else if let Filter::AnyOf(filters) = filter {
            (filters.iter()).any(|&filter| self.passes_printed(t, slot, filter, words))
        } else {
            debug_assert!(
                matches!(filter, Filter::Any),
                "the card table refuses a graveyard filter of anything but a type line"
            );
            true
        }
    }

    /// The number of card types among the cards in the named graveyards (see [CR 300.1]): "The card
    /// types are artifact, battle, conspiracy, creature, dungeon, enchantment, instant,
    /// kindred, land, phenomenon, plane, planeswalker, scheme, sorcery, and vanguard." Each type
    /// counts once, however many cards have it. A token in a graveyard is not a card
    /// (see [CR 108.2]) and counts for nothing in the moment before it ceases to exist
    /// (see [CR 111.7]): "A token that's in a zone other than the battlefield ceases to exist." The
    /// graveyards are read in seat order, a shared graveyard once. The layers pass the
    /// ability's controller as they apply (see [CR 109.5]): "For a static ability, this is
    /// the current controller of the object it's on."
    ///
    /// A split card has the card types of both halves there (see [CR 709.4c]): "A split card
    /// has each card type specified on either of its halves". The effects that change the
    /// characteristics of cards in other zones are not read here: their filters may read a
    /// graveyard card's power, which a characteristic-defining ability of this kind defines
    /// by this count.
    ///
    /// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
    /// [CR 108.2]: https://yawgatog.com/resources/magic-rules/#R1082
    /// [CR 111.7]: https://yawgatog.com/resources/magic-rules/#R1117
    /// [CR 709.4c]: https://yawgatog.com/resources/magic-rules/#R7094c
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    #[cold]
    #[inline(never)]
    pub fn card_types_in_graveyard_scope(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
    ) -> usize {
        let owners = self.graveyard_owners(scope, you);
        usize::try_from(self.graveyard_card_types(t, owners).0.count_ones())
            .expect("a bit count fits in usize")
    }

    /// The number of card types among the cards exiled with `source` (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." A token is not a card.
    #[cold]
    #[inline(never)]
    pub fn exiled_card_types(&self, t: &GameTable, source: ObjectRef<L>) -> u32 {
        let mut types = Types::NONE;
        for slot in self.exiled_with(source).iter() {
            if self.object(slot).is_token() {
                continue;
            }
            types = types.union(if t.can(Capability::OtherZoneCharacteristics) {
                self.types_without_reach(t, slot)
            } else {
                self.definition(slot).face(t).types
            });
        }
        types.0.count_ones()
    }

    /// The total power of the cards exiled with `source` (see [CR 702.167c]): "An ability of a
    /// permanent may refer to the exiled cards used to craft it." Each has the power it has in
    /// exile, where its characteristic-defining ability applies (see [CR 604.3]):
    /// "Characteristic-defining abilities function in all zones." A token is not a card. A total
    /// below 0 counts as 0, as every [`Amount`] does.
    ///
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    #[cold]
    #[inline(never)]
    pub fn exiled_power(&self, t: &GameTable, source: ObjectRef<L>) -> usize {
        self.exiled_power_by(t, source, |slot, amount, you, words| {
            self.defined(t, slot, amount, you, words)
        })
    }

    /// [`State::exiled_power`] with the amounts of each card's own abilities read by `defined`,
    /// which the layers call as they apply.
    pub fn exiled_power_by(
        &self,
        t: &GameTable,
        source: ObjectRef<L>,
        defined: impl Fn(L::Slot, &Amount, Option<Seat>, &Words) -> usize,
    ) -> usize {
        use crate::layout::Number as _;
        let total = (self.exiled_with(source).iter())
            .filter(|&slot| !self.object(slot).is_token())
            .map(|slot| {
                let read = |amount: &Amount, you, words: &Words| defined(slot, amount, you, words);
                self.trace_pt_by(t, slot, read, |_, _, _| {}).0.to_i64()
            })
            .fold(0, i64::saturating_add);
        usize::try_from(total).unwrap_or(0)
    }

    /// The number of colors among the cards exiled with `source`, at most five (see
    /// [CR 105.1]): "There are five colors in the Magic game: white, blue, black, red, and
    /// green." A token is not a card. The layers call this as they apply layer 7a, after listing the
    /// effects that change the colors of cards in other zones ([`State::reaching`]), which apply
    /// in layer 5.
    ///
    /// [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
    #[cold]
    #[inline(never)]
    pub fn exiled_colors_count(&self, t: &GameTable, source: ObjectRef<L>) -> usize {
        let colors = (self.exiled_with(source).iter())
            .filter(|&slot| !self.object(slot).is_token())
            .fold(vellum_card::Colors::NONE, |colors, slot| {
                colors.union(self.colors(t, slot))
            });
        colors.0.count_ones() as usize
    }

    /// The card types counted by [`Self::card_types_in_graveyard_scope`], also used by the
    /// inspector to list the distinct types behind a count.
    pub fn graveyard_card_types(&self, t: &GameTable, owners: PlayerSet) -> Types {
        let mut types = Types::NONE;
        for player in owners.in_seat_order() {
            for &slot in self.graveyard(player) {
                if self.object(slot).is_token() {
                    continue;
                }
                types = types.union(if t.can(Capability::OtherZoneCharacteristics) {
                    self.types_without_reach(t, slot)
                } else {
                    self.definition(slot).face(t).types
                });
            }
        }
        types
    }
}

/// Whether `filter` reads `you` (through a player reference other than `EachPlayer`).
fn depends_on_you(filter: Filter) -> bool {
    match filter {
        Filter::Whose(p) | Filter::Owned(p) => !matches!(p, Players::EachPlayer),
        Filter::Not(f) | Filter::SharesNameWithAnother(f) => depends_on_you(*f),
        // What a spell targets is read for its controller, and an Aura "you control" is one
        // of the reader's.
        Filter::Targets { .. } | Filter::EnchantedByYou => true,
        Filter::All(fs) | Filter::AnyOf(fs) => fs.iter().any(|&f| depends_on_you(f)),
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::Warped
        | Filter::Renowned
        | Filter::GreatestOfController(..)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::Modal
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::SharesCreatureTypeWithThis
        | Filter::NoAbilities
        | Filter::SameNameAs(_)
        | Filter::AttachedTo(_)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::InZone(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use vellum_card::definition::Shape;
    use vellum_card::{
        Ability, Amount, CardDef, CounterKind, Face, Filter, LayerSpec, Modification, Objects,
        Players, Types, Words, Zone,
    };

    use crate::format::Format;
    use crate::ids::Seat;
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::state::State;
    use crate::table::{CardTable, GameTable};

    static HUGE_POWER: CardDef = CardDef {
        name: "Test Huge Power",
        shape: Shape::Single,
        faces: &[Face {
            name: "Test Huge Power",
            types: Types::CREATURE,
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[vellum_card::phrases::power_is(&Amount::Times(
                    255,
                    &Amount::Times(
                        255,
                        &Amount::Times(255, &Amount::Times(255, &Amount::Fixed(1))),
                    ),
                ))],
            })],
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static TABLE: CardTable = CardTable::new(&[&HUGE_POWER]);

    #[test]
    fn large_defined_power_exceeds_i32_max() {
        let deck: &[(u8, &str)] = &[(60, "Test Huge Power")];
        let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
        let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
        let slot = s.library(Seat::P0)[0];
        s.board().place(slot, Zone::Graveyard).unwrap();
        let expected = 255_i64.pow(4);
        assert!(expected > i64::from(i32::MAX));
        assert_eq!(s.power(&t, slot), expected);
    }

    /// Every kind of amount that a static ability may read. A definition is refused by the card
    /// table or answered here: the amounts that pass the table are read without a panic for a card
    /// off the battlefield.
    #[test]
    fn every_amount_the_table_admits_is_read_off_the_battlefield() {
        const fn hand(players: &'static Players) -> Objects {
            Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }
        }
        const fn all(zone: Zone) -> Objects {
            Objects::All {
                zone,
                filter: Filter::Any,
            }
        }
        static ALL_HANDS: Objects = all(Zone::Hand);
        static YOUR_HAND: Objects = hand(&Players::You);
        static OPPOSING_HANDS: Objects = hand(&Players::EachOpponent);
        static EVERY_HAND: Objects = hand(&Players::EachPlayer);
        static CHOSEN_HAND: Objects = hand(&Players::Chosen);
        static THEIR_HAND: Objects = hand(&Players::ThatPlayer);
        static CREATURES_IN_HAND: Objects = Objects::InZoneOf {
            zone: Zone::Hand,
            players: &Players::You,
            filter: Filter::Types(Types::CREATURE),
        };
        static PERMANENTS: Objects = all(Zone::Battlefield);
        static LIBRARIES: Objects = all(Zone::Library);
        static GRAVEYARDS: Objects = all(Zone::Graveyard);
        static EXILED: Objects = all(Zone::Exile);
        static OWNED_IN_EXILE: Objects = Objects::All {
            zone: Zone::Exile,
            filter: Filter::Owned(&Players::You),
        };
        static CARDS: Amount = Amount::Count(&YOUR_HAND);
        static SPEED: Amount = Amount::Speed(Players::You);
        static COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
        // The cards each amount counts at the start of a game, when both players hold seven
        // cards; `None` for an amount the table refuses.
        let amounts = [
            (Amount::Count(&YOUR_HAND), Some(7)),
            (Amount::Count(&OPPOSING_HANDS), Some(7)),
            (Amount::Count(&EVERY_HAND), Some(14)),
            (Amount::Count(&ALL_HANDS), Some(14)),
            // A card off the battlefield has chosen no player.
            (Amount::Count(&CHOSEN_HAND), Some(0)),
            (Amount::Times(2, &CARDS), Some(14)),
            (Amount::Plus(1, &CARDS), Some(8)),
            (Amount::Sum(&CARDS, &CARDS), Some(14)),
            (Amount::AtMost(5, &CARDS), Some(5)),
            (Amount::DividedBy { of: &CARDS, by: 2 }, Some(3)),
            (
                Amount::Half {
                    of: &CARDS,
                    round_up: true,
                },
                Some(4),
            ),
            (Amount::Count(&PERMANENTS), Some(0)),
            (Amount::Count(&GRAVEYARDS), Some(0)),
            (Amount::Count(&OWNED_IN_EXILE), Some(0)),
            (Amount::CardTypesAmong(&GRAVEYARDS), Some(0)),
            (Amount::Life(Players::You), Some(20)),
            (Amount::Count(&THEIR_HAND), None),
            (Amount::Count(&CREATURES_IN_HAND), None),
            (Amount::Count(&LIBRARIES), None),
            (Amount::Count(&EXILED), None),
            (Amount::Life(Players::EachOpponent), None),
            (Amount::Power(Objects::This), None),
            // The layers read these two on a permanent, and nothing reads them elsewhere.
            (Amount::Speed(Players::You), None),
            (Amount::Times(2, &SPEED), None),
            (Amount::Counters(Objects::This, CounterKind::PlusOne), None),
            (Amount::Sum(&CARDS, &COUNTERS), None),
        ];
        let deck: &[(u8, &str)] = &[(60, "Test Huge Power")];
        let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
        let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
        for seat in [Seat::P0, Seat::P1] {
            for _ in 0..7 {
                let card = s.library(seat)[0];
                s.board().place(card, Zone::Hand).unwrap();
            }
        }
        let slot = s.library(Seat::P0)[0];
        for (amount, expected) in amounts {
            let amount: &'static Amount = Box::leak(Box::new(amount));
            let parts: &'static [Modification] =
                Box::leak(Box::new([vellum_card::phrases::power_is(amount)]));
            let applied = crate::static_ability::applied(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: parts,
            });
            let refused = expected
                .is_none()
                .then_some(crate::static_ability::Unapplied::Amount);
            assert_eq!(applied.err(), refused, "{amount:?}");
            if let Some(expected) = expected {
                let read = s.defined(&t, slot, amount, Some(Seat::P0), &Words::default());
                assert_eq!(read, expected, "{amount:?}");
            }
        }
    }
}
