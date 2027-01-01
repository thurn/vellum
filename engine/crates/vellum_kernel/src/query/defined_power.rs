//! Abilities that define or set power and toughness off the battlefield.
//!
//! Implements: CR 604.3
//!
//! A characteristic-defining ability works in every zone ([CR 604.3]): "Characteristic-defining
//! abilities function in all zones. They also function outside the game and before the game
//! begins." On the battlefield the layers apply it in layer 7a (`vellum_rules`' `layers`). A
//! card in any other zone, or a spell on the stack, has no layer results, so its power and
//! toughness are read here: Tarmogoyf in a graveyard counts itself among the cards there.
//!
//! The card table admits a "power is equal to [amount]" only as a characteristic-defining
//! ability (`static_ability::read_amounts`), and only amounts the layers can read as they
//! apply, so this module evaluates exactly those. A game with no such card pays one test of
//! [`Capability::DefinesPt`] for each read off the battlefield.
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::mana::devotion_symbols;
use vellum_card::{Amount, Filter, Modification, Objects, PaidAmount, Players, Stat, Words, Zone};

use crate::copiable::Copiable;
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::static_ability::{self, GraveyardScope, HandScope, exiled_owned, graveyard_cards};
use crate::table::{Capability, GameTable};

/// Reads an amount for the card in a slot, for a player if it names one, through text changes.
type CardAmount<'a, L> = &'a dyn Fn(<L as Layout>::Slot, &Amount, Option<Seat>, &Words) -> usize;

impl<L: Layout> State<L> {
    /// The power and toughness of the object in `slot`, which is not a permanent: its
    /// copiable values ([`State::copiable_pt`]), then what its characteristic-defining
    /// abilities define (see [CR 613.4a]): "Layer 7a: Effects from characteristic-defining
    /// abilities that define power and/or toughness are applied." The effects that reach other
    /// zones change no power, but the object's own static ability or a sticker on it may set its
    /// base values in layer 7b. A few tests while the game has none of these.
    ///
    /// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
    #[inline]
    pub(crate) fn pt_elsewhere(&self, t: &GameTable, slot: L::Slot) -> (L::Pt, L::Pt) {
        if t.can_either(Capability::DefinesPt, Capability::KeepsCounters)
            || (t.can(Capability::ReachesElsewhere) && self.reaches_elsewhere())
            || self.has_sheets()
        {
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
        let zone = self.object(slot).zone;
        let values = self.copiable(slot);
        if self.lost_abilities_in_graveyard(t, slot) {
            let (p, tough) = self.copiable_pt(t, slot);
            let (mut power, mut toughness) = (L::Pt::from(p), L::Pt::from(tough));
            if let Some(size) = self.sticker_size_elsewhere(t, slot, values) {
                (power, toughness) = size;
                record(vellum_card::Layer::PtSetting, power, toughness);
            }
            if t.can(Capability::ReachesElsewhere) && self.reaches_elsewhere() {
                let words = self.words_of(slot);
                self.apply_reach_pt(
                    t,
                    (slot, zone),
                    values,
                    &words,
                    None,
                    &mut power,
                    &mut toughness,
                    record,
                );
            }
            return self.counted_elsewhere(t, slot, (power, toughness), record);
        }
        // see CR 108.4a: "If anything asks for the controller of a card that doesn't have one
        // (because it's not a permanent or spell), use its owner instead." A card in a shared
        // library or graveyard has no owner, so any count that depends on "you" is zero.
        let you = self.controller_or_owner(slot);
        let pt = self.pt_of_values(t, values, (slot, zone, you), None, defined, record);
        self.counted_elsewhere(t, slot, pt, record)
    }

    /// `pt` with what the counters on the card in `slot` add, in a game whose cards may keep
    /// their counters as they leave the battlefield.
    fn counted_elsewhere(
        &self,
        t: &GameTable,
        slot: L::Slot,
        pt: (L::Pt, L::Pt),
        record: &mut dyn FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        if t.can(Capability::KeepsCounters) {
            self.with_counters_elsewhere(slot, pt, record)
        } else {
            pt
        }
    }

    /// The power and toughness that the copiable `values` of the object in `slot` give it off the
    /// battlefield, for `you`: [`State::trace_pt_by`] of the face the object has now, or of
    /// another it would be cast with.
    fn pt_of_values(
        &self,
        t: &GameTable,
        values: Copiable<L>,
        (slot, zone, you): (L::Slot, Zone, Option<Seat>),
        prospective_controller: Option<Seat>,
        defined: &dyn Fn(&Amount, Option<Seat>, &Words) -> usize,
        record: &mut dyn FnMut(vellum_card::Layer, L::Pt, L::Pt),
    ) -> (L::Pt, L::Pt) {
        let mut power = L::Pt::from(values.power(t));
        let mut toughness = L::Pt::from(values.toughness(t));
        let omits_definitions = values.omits_pt_definitions(t);
        let self_static = values.facts(t).has_off_battlefield_static();
        let reaches = t.can(Capability::ReachesElsewhere) && self.reaches_elsewhere();
        let stickered = self.sticker_size_elsewhere(t, slot, values);
        if omits_definitions && !self_static && !reaches && stickered.is_none() {
            return (power, toughness);
        }
        let words = self.words_of(slot);
        let number = |amount: &Amount| {
            use crate::layout::Number as _;
            let amount = self.amount_this_turn(amount, you);
            if let Some(chosen) = self.chosen_definition(amount, Some(slot)) {
                return L::Pt::saturating_from_i64(chosen);
            }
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
                    | Modification::LoseThisAbility
                    | Modification::LoseKeywords(_)
                    | Modification::LoseProtectionFrom(_)
                    | Modification::LoseProtection
                    | Modification::LoseBandsWithOther
                    | Modification::LoseWard
                    | Modification::LoseLandwalk
                    | Modification::CantHaveKeywords(_)
                    | Modification::SetColorWords(_)
                    | Modification::AddColorWords(_)
                    | Modification::Chosen { .. }
                    | Modification::SetBasePt(..)
                    | Modification::SwitchPt
                    | Modification::AddProtection(_)
                    | Modification::GrantEscape
                    | Modification::SnowLandwalkOfChosenType
                    | Modification::HexproofFromChosenColor
                    | Modification::ColorOfManaProduced
                    | Modification::HexproofFromOwnColors
                    | Modification::GrantRetrace
                    | Modification::GrantJumpStart
                    | Modification::GrantEscapeFor(_)
                    | Modification::GrantEscapeAt { .. }
                    | Modification::GrantBeamMeUp { .. }
                    | Modification::GrantMiracle(_)
                    | Modification::GrantMiracleReduced(_)
                    | Modification::BorrowKeywords { .. }
                    | Modification::BorrowProtection(_)
                    | Modification::BorrowColorProtection(_)
                    | Modification::StickerAbilities(_)
                    | Modification::GrantDredge(_)
                    | Modification::GrantMayhem
                    | Modification::AddEveryBasicLandType
                    | Modification::AddEveryNonbasicLandType
                    | Modification::AddEveryLandType
                    | Modification::GrantFlashback { .. }
                    | Modification::GrantToCards(_)
                    | Modification::GrantEncoreForManaValue
                    | Modification::SetName(_)
                    | Modification::AllNames(_)
                    | Modification::CopyEntryChoice
                    | Modification::FullTextOfGraveyardTop { .. }
                    | Modification::ReadColorWordsAsChosen
                    | Modification::ControlBy(_)
                    | Modification::ControlledByMonarch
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
        // A sticker was put on the object after it got the timestamp of its own abilities.
        if let Some(size) = stickered {
            (power, toughness) = size;
            record(vellum_card::Layer::PtSetting, power, toughness);
        }
        if reaches {
            self.apply_reach_pt(
                t,
                (slot, zone),
                values,
                &words,
                prospective_controller,
                &mut power,
                &mut toughness,
                record,
            );
        }
        (power, toughness)
    }

    /// The value of `amount`, which a static ability of the object in `slot`, off the
    /// battlefield, reads of that object for `you`, its owner (or `None` in a shared library or graveyard),
    /// through `words`, its text changes: the amounts `static_ability::read_amounts` admits.
    /// A count of permanents reads their layer results, as they stand.
    #[allow(
        clippy::match_wildcard_for_single_variants,
        reason = "the guards pick amounts by shape"
    )]
    fn defined(
        &self,
        t: &GameTable,
        slot: L::Slot,
        amount: &Amount,
        you: Option<Seat>,
        words: &Words,
    ) -> usize {
        match *amount {
            // A card that is no permanent isn't attacking.
            ref sized if let Some((_, otherwise)) = static_ability::while_attacking(sized) => {
                self.defined(t, slot, otherwise, you, words)
            }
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
            Amount::Greatest(Stat::ManaValue, &Objects::And(a, b)) => self
                .defined(t, slot, &Amount::Greatest(Stat::ManaValue, a), you, words)
                .max(self.defined(t, slot, &Amount::Greatest(Stat::ManaValue, b), you, words)),
            Amount::Greatest(Stat::ManaValue, objects)
                if let Some((scope, filter)) = graveyard_cards(objects) =>
            {
                self.greatest_graveyard_mana_value(t, scope, you, filter, words)
            }
            Amount::Count(objects) if let Some((owners, quality)) = exiled_owned(objects) => you
                .map_or(0, |you| {
                    self.exiled_cards_of(t, you, owners, quality, words)
                }),
            Amount::Count(objects) if crate::filter::foretold_you_own(objects) => {
                self.foretold_cards_owned(you)
            }
            ref most if static_ability::most_in_an_opponents_hand(most) => {
                self.most_cards_in_an_opponents_hand(you, None)
            }
            // Its owner's hand counts the card itself while it is there. Only a permanent has
            // chosen a player.
            Amount::Count(objects) if let Some(scope) = HandScope::of(objects) => {
                self.cards_in_hand_scope(scope, you, None)
            }
            // "The number of other creature cards in your graveyard".
            Amount::Count(objects)
                if let Some((scope, filter)) = static_ability::other_graveyard_cards(objects) =>
            {
                self.other_graveyard_cards_passing(t, slot, (scope, filter), you, words)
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
            // "The number of experience counters you have" (see CR 122.1): a card off the battlefield
            // reads its owner's, and "your opponents have" adds up those of its owner's opponents.
            Amount::PlayerCounters(players @ (Players::You | Players::EachOpponent), kind) => {
                you.map_or(0, |you| self.counters_defined(you, players, kind))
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
            // A card keeps its stickers in every public zone (see CR 123.5).
            Amount::NameStickers {
                on: Some(Objects::This),
                metric,
            } => self.counted_on_stickers(slot, metric),
            // An X/X token's X lasts as long as the permanent (`Ability::sized_by_x`): off the
            // battlefield, until it ceases to exist, it has none.
            // Nor does it remember what created it, nor has it devoured or noted anything, nor was
            // any life paid as it entered.
            Amount::X
            | Amount::Counters(Objects::Creator, _)
            | Amount::Devoured(Objects::This)
            | Amount::Paid(PaidAmount::EntryLifePaid(Objects::This))
            | Amount::GreatestExiledThisTurn(Objects::This)
            | Amount::LargestStoredResultGroup(Objects::This) => 0,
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
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::CrewPaymentCount
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorsSpent
                | PaidAmount::ColorsSpentOf(_)
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentFrom { .. }
                | PaidAmount::ManaSpentFromType { .. }
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::ManaSpent(_),
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::Quotient(..)
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::DieResult
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)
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
        if t.can(Capability::AddsAllNames) {
            let names = permanents.into_iter().map(|slot| self.names_of(t, slot));
            return crate::filter::different_names(names);
        }
        let names: Vec<_> = (permanents.into_iter())
            .map(|slot| self.permanent_name(t, slot))
            .filter(|name| !name.is_empty())
            .collect();
        crate::filter::count_different(names)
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
        } else if let Filter::ColorWords(colors) = filter {
            // Every effect that reaches a graveyard with a color is listed before the layers apply,
            // and layer 5 comes before the power that reads it (see CR 613.1).
            (self.colors(t, slot)).intersects(colors.read(words))
        } else if let Filter::Named(name) = filter {
            self.has_name(t, slot, name)
        } else if let Filter::Stickered(kind) = filter {
            self.is_stickered(slot, kind)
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
mod graveyards;
pub use exiled::{ExiledCards, PtStat};
mod filter;
mod hands;
mod signed;
mod spell;
mod symbols;

use filter::depends_on_you;
pub(crate) use signed::reads as reads_signed;
pub use signed::reads_opponents_life;

#[cfg(test)]
mod tests;
