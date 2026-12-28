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

use crate::copiable::Copiable;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::player_set::PlayerSet;
use crate::state::{State, ZoneKey};
use crate::static_ability::{self, GraveyardScope, HandScope, exiled_you_own, graveyard_cards};
use crate::table::{Capability, GameTable};

/// Reads an amount for the card in a slot, for a player if it names one, through text changes.
type CardAmount<'a, L> = &'a dyn Fn(<L as Layout>::Slot, &Amount, Option<Seat>, &Words) -> usize;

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
            self.trace_pt(t, slot, &mut |_, _, _| {})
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
        record: &mut dyn FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let defined =
            |amount: &Amount, you, words: &Words| self.defined(t, slot, amount, you, words);
        self.trace_pt_by(t, slot, &defined, record)
    }

    /// [`State::trace_pt`] with each amount read by `defined`, for the object's owner through
    /// its text changes: the layers read the battlefield as they have left it so far.
    fn trace_pt_by(
        &self,
        t: &GameTable,
        slot: L::Slot,
        defined: &dyn Fn(&Amount, Option<Seat>, &Words) -> usize,
        record: &mut dyn FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        // See CR 613.1f and see CR 208.2a: if a card in a graveyard loses all abilities, its
        // characteristic-defining P/T ability doesn't apply in layer 7a and any * is 0.
        if self.lost_abilities_in_graveyard(t, slot) {
            let (power, toughness) = self.copiable_pt(t, slot);
            return (L::Pt::from(power), L::Pt::from(toughness));
        }
        // see CR 108.4a: "If anything asks for the controller of a card that doesn't have one
        // (because it's not a permanent or spell), use its owner instead." A card in a shared
        // library or graveyard has no owner, so any count that depends on "you" is zero.
        let you = self.controller_or_owner(slot);
        self.pt_of_values(t, self.copiable(slot), (slot, you), defined, record)
    }

    /// The power and toughness that the copiable `values` of the object in `slot` give it off the
    /// battlefield, for `you`: [`State::trace_pt_by`] of the face the object has now, or of
    /// another it would be cast with.
    #[allow(clippy::too_many_lines, reason = "one arm per modification")]
    fn pt_of_values(
        &self,
        t: &GameTable,
        values: Copiable<L>,
        (slot, you): (L::Slot, Option<Seat>),
        defined: &dyn Fn(&Amount, Option<Seat>, &Words) -> usize,
        record: &mut dyn FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let mut power = L::Pt::from(values.power(t));
        let mut toughness = L::Pt::from(values.toughness(t));
        let omits_definitions = values.omits_pt_definitions(t);
        let self_static = values.facts(t).has_off_battlefield_static();
        if omits_definitions && !self_static {
            return (power, toughness);
        }
        let words = self.words_of(slot);
        let number = |amount: &Amount| {
            use crate::layout::Number as _;
            self.signed_definition(amount, you).map_or_else(
                || L::Pt::saturating_from_usize(defined(amount, you, &words)),
                L::Pt::saturating_from_i64,
            )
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
                    | Modification::RemoveSupertypes(_)
                    | Modification::RemoveSubtype(_)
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
                    | Modification::LoseNonManaAbilities
                    | Modification::LoseCreatureTypes
                    | Modification::LoseLandTypes
                    | Modification::LoseAbility(_)
                    | Modification::LoseKeywords(_)
                    | Modification::LoseProtectionFrom(_)
                    | Modification::LoseProtection
                    | Modification::LoseWard
                    | Modification::CantHaveKeywords(_)
                    | Modification::SetColorWords(_)
                    | Modification::AddColorWords(_)
                    | Modification::Chosen { .. }
                    | Modification::SetBasePt(..)
                    | Modification::SwitchPt
                    | Modification::AddProtection(_)
                    | Modification::GrantEscape
                    | Modification::HexproofFromChosenColor
                    | Modification::GrantRetrace
                    | Modification::GrantJumpStart
                    | Modification::GrantBeamMeUp { .. }
                    | Modification::BorrowKeywords { .. }
                    | Modification::BorrowProtection(_)
                    | Modification::GrantDredge(_)
                    | Modification::GrantMayhem
                    | Modification::AddEveryBasicLandType
                    | Modification::GrantFlashback { .. }
                    | Modification::GrantToCards(_)
                    | Modification::SetName(_)
                    | Modification::CopyEntryChoice
                    | Modification::ReadColorWordsAsChosen
                    | Modification::ControlBy(_)
                    | Modification::SetBasePower(_)
                    | Modification::SetBaseToughness(_)
                    | Modification::AddEveryCreatureType
                    | Modification::CopyCreatureTypesFrom(_)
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
            Amount::Fraction {
                of,
                divisor,
                round_up,
            } => {
                let whole = self.defined(t, slot, of, you, words);
                usize::try_from(vellum_card::fraction(whole as u64, divisor, round_up))
                    .unwrap_or(usize::MAX)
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
                &(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }
                | Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })),
            ) => {
                let colors = self
                    .permanents_passing(t, filter, you, words)
                    .fold(vellum_card::Colors::NONE, |colors, permanent| {
                        colors.union(self.colors(t, permanent))
                    });
                colors.0.count_ones() as usize
            }
            // "The number of basic land types among lands you control" and "the number of
            // differently named lands you control".
            Amount::Distinct(
                quality @ (vellum_card::Quality::BasicLandType | vellum_card::Quality::Name),
                &(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }
                | Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                })),
            ) => {
                let permanents: Vec<_> = self.permanents_passing(t, filter, you, words).collect();
                if quality == vellum_card::Quality::Name {
                    self.names_among(t, permanents)
                } else {
                    basic_land_types_among(|subtype| {
                        (permanents.iter()).any(|&slot| self.has_subtype(t, slot, subtype))
                    })
                }
            }
            Amount::Counters(Objects::This, kind) => {
                use crate::layout::Number as _;
                usize::try_from(self.counters_of(slot, kind).to_i64()).unwrap_or(0)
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
            Amount::UnlockedDoors(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            }) => {
                let rooms = self.permanents_passing(t, filter, you, words).collect();
                usize::try_from(self.unlocked_doors(t, rooms)).unwrap_or(usize::MAX)
            }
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
            // Off the battlefield it is a new object, which has exiled no cards (see CR 400.7).
            Amount::Count(objects) if let Some(cards) = ExiledCards::of(objects) => {
                usize::try_from(self.exiled_with_count(t, self.object_ref(slot), cards))
                    .unwrap_or(usize::MAX)
            }
            Amount::Greatest(Stat::ManaValue, objects)
                if let Some((scope, filter)) = graveyard_cards(objects) =>
            {
                self.greatest_graveyard_mana_value(t, scope, you, filter, words)
            }
            Amount::Count(objects) if let Some(quality) = exiled_you_own(objects) => {
                self.owned_exiled_cards(t, you, quality, words)
            }
            Amount::Count(objects) if crate::filter::foretold_you_own(objects) => {
                self.foretold_cards_owned(you)
            }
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
            // "The life you've lost this turn": a card off the battlefield reads its owner's, if any.
            Amount::Tally(players, tally, span) => you.map_or(0, |you| {
                usize::try_from(self.tally_for(t, you, players, tally, span)).unwrap_or(0)
            }),
            Amount::ManaValue(ref objects)
                if let Some(filter) = static_ability::permanents_or_others(objects) =>
            {
                self.mana_values_elsewhere(t, filter, you, words)
            }
            Amount::Power(ref objects) if let Some(cards) = ExiledCards::of(objects) => {
                self.exiled_total(t, self.object_ref(slot), cards, PtStat::Power)
            }
            Amount::Toughness(ref objects) if let Some(cards) = ExiledCards::of(objects) => {
                self.exiled_total(t, self.object_ref(slot), cards, PtStat::Toughness)
            }
            Amount::ManaValue(Objects::ExiledWithThis) => {
                self.exiled_mana_value(t, self.object_ref(slot))
            }
            Amount::Distinct(vellum_card::Quality::Color, Objects::ExiledWithThis) => {
                self.exiled_colors_count(t, self.object_ref(slot))
            }
            // An X/X token's X lasts as long as the permanent (`Ability::sized_by_x`): off the
            // battlefield, until it ceases to exist, it has none.
            // Nor does it remember what created it, nor has it devoured anything.
            Amount::X | Amount::Counters(Objects::Creator, _) | Amount::Devoured(Objects::This) => {
                0
            }
            // see CR 700.5: "A player's devotion to [color] is equal to the number of mana symbols
            // of that color among the mana costs of permanents that player controls." Daxos,
            // Blessed by the Sun in a hand reads its owner's devotion to white. A card in a
            // shared zone has no owner, so no player's devotion.
            Amount::Devotion {
                players: Players::You,
                colors,
            } => you.map_or(0, |you| self.devotion_of(t, you, words.colors_of(colors))),
            Amount::ManaSymbols { objects, colors } => {
                self.mana_symbols_elsewhere(t, (&objects, words.colors_of(colors)), you, words)
            }
            // Archpriest of Iona in a hand counts its owner's party (see CR 700.8).
            Amount::Party(Players::You) => {
                you.map_or(0, |you| usize::from(self.party_size(t, you)))
            }
            Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedThisWay
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::ChosenNumber
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::TimesKickedOf(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::Difference(..)
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::UpkeepManaSpent(_)
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_) => unreachable!(
                "the card table refuses an amount a characteristic-defining ability cannot read"
            ),
        }
    }

    /// The number of different names among `permanents`. A face-down permanent has no name (see
    /// CR 708.2a), so it adds none.
    pub fn names_among(
        &self,
        t: &GameTable,
        permanents: impl IntoIterator<Item = L::Slot>,
    ) -> usize {
        let mut names: Vec<_> = (permanents.into_iter())
            .map(|slot| self.permanent_name(t, slot))
            .filter(|name| !name.is_empty())
            .collect();
        crate::sorting::sort(&mut names);
        names.dedup();
        names.len()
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

    /// The devotion of `you` to `colors` (see CR 700.5): the symbols of those colors in the
    /// mana costs of the permanents `you` control, each cost after copy effects, each token
    /// of a stack counted.
    #[cold]
    #[inline(never)]
    pub fn devotion_of(&self, t: &GameTable, you: Seat, colors: vellum_card::Colors) -> usize {
        let mut total = (self.battlefield().iter())
            .filter(|&&slot| self.controller(slot) == you)
            .map(|&slot| {
                let symbols = devotion_symbols(self.copiable(slot).mana_cost(t), colors);
                let each = usize::try_from(symbols).unwrap_or(usize::MAX);
                each.saturating_mul(usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX))
            })
            .fold(0, usize::saturating_add);
        let extra = t.rules_of(crate::rule_changes::RuleKind::ExtraDevotion);
        if !extra.is_empty() {
            total = total.saturating_add(self.extra_devotion_of(t, you, extra));
        }
        total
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
            // The layers name that player themselves. Off the battlefield there is none.
            HandScope::AttachedController => PlayerSet::NOBODY,
        };
        (players.in_seat_order())
            .map(|seat| usize::try_from(self.hand_size(seat)).unwrap_or(usize::MAX))
            .fold(0, usize::saturating_add)
    }

    /// The players whose graveyards `scope` names for `you`, the controller of the ability or
    /// the owner of its card off the battlefield. Nobody's without one, and a shared graveyard,
    /// which is every player's, once.
    pub(super) fn graveyard_owners(&self, scope: GraveyardScope, you: Option<Seat>) -> PlayerSet {
        match scope {
            GraveyardScope::All => self.zone_owners(Zone::Graveyard),
            GraveyardScope::Controller => you.map_or(PlayerSet::NOBODY, PlayerSet::only),
            GraveyardScope::Opponents => you.map_or(PlayerSet::NOBODY, |u| self.opponents_of(u)),
            GraveyardScope::AttachedController => PlayerSet::NOBODY,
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

    /// The cards in the named graveyards that pass `filter`, one built only from what is printed
    /// on a card ([`crate::static_ability::reads_printed`]), its subtype words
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

    /// The greatest mana value among the cards in the graveyards `scope` names that pass
    /// `filter`, and 0 with none, as "the greatest mana value among cards in your graveyard"
    /// reads it. Which cards count is as [`State::graveyard_cards_passing`] says.
    #[cold]
    #[inline(never)]
    pub fn greatest_graveyard_mana_value(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
        filter: Filter,
        words: &Words,
    ) -> usize {
        let greatest = self
            .graveyard_owners(scope, you)
            .in_seat_order()
            .flat_map(|seat| self.graveyard(seat).iter().copied())
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && (matches!(filter, Filter::Any)
                        || self.passes_printed(t, slot, filter, words))
            })
            .map(|slot| self.mana_value(t, slot))
            .max();
        usize::try_from(greatest.unwrap_or(0)).unwrap_or(usize::MAX)
    }

    /// Whether the card in `slot`, in a graveyard, passes `filter`, one that asks only for
    /// what is printed on a card ([`crate::static_ability::reads_printed`]).
    pub(super) fn passes_printed(
        &self,
        t: &GameTable,
        slot: L::Slot,
        filter: Filter,
        words: &Words,
    ) -> bool {
        if let Filter::Types(types) = filter {
            self.types_without_reach(t, slot).intersects(types)
        } else if let Filter::Supertypes(supertypes) = filter {
            self.copiable(slot).supertypes(t).intersects(supertypes)
        } else if let Filter::SubtypeWord(word) = filter {
            self.has_subtype_without_reach(t, slot, word.read(words))
        } else if let Filter::Named(name) = filter {
            self.has_name(t, slot, name)
        } else if matches!(filter, Filter::HasAdventure) {
            self.has_adventure(t, slot)
        } else if matches!(filter, Filter::HasCycling) {
            crate::filter::has_own_cycling(self, t, slot)
        } else if matches!(filter, Filter::HasFlashback) {
            crate::filter::printed_flashback(self, t, slot)
        } else if matches!(filter, Filter::DoubleFaced) {
            self.is_double_faced(t, slot)
        } else if matches!(filter, Filter::Historic) {
            (Filter::HISTORIC_PARTS.iter()).any(|&part| self.passes_printed(t, slot, part, words))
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

/// The number of basic land types some permanent has, where `has` says whether one has a subtype
/// (see [CR 305.6]): "The basic land types are Plains, Island, Swamp, Mountain, and Forest."
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub fn basic_land_types_among(has: impl Fn(vellum_card::Subtype) -> bool) -> usize {
    (vellum_card::BasicLandTypes::SUBTYPES.iter())
        .filter(|&&(_, subtype)| has(subtype))
        .count()
}

mod buried;
mod exiled;
pub use exiled::{ExiledCards, PtStat};
mod filter;
mod signed;
mod spell;
mod symbols;

use filter::depends_on_you;
pub(crate) use signed::reads as reads_signed;
pub use signed::reads_opponents_life;

#[cfg(test)]
mod tests;
