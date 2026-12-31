//! What a filter of spells reads of how a spell is cast.

use super::{Filter, Stat, StatValue};
use crate::ids::Zone;

impl Filter {
    /// A spell on the stack that was cast from its owner's hand: "target spell that wasn't cast from
    /// its owner's hand", under [`Filter::Not`]. As a card file writes [`Filter::CastFrom`].
    #[allow(non_upper_case_globals)]
    pub const CastFromOwnersHand: Filter = Filter::CastFrom(Zone::Hand);

    /// A spell cast from anywhere other than its caster's hand, in the `spells` of a
    /// [`crate::Governed::SpellCosts`]: Bilbo, Thief in the Night's "Spells you cast from anywhere
    /// other than your hand". Another player's hand is not your hand.
    #[allow(non_upper_case_globals)]
    pub const CastFromOutsideHand: Filter = Filter::Not(&Filter::InZone(Zone::Hand));

    /// Whether this is [`Filter::CastFromOutsideHand`].
    pub const fn is_cast_from_outside_hand(&self) -> bool {
        matches!(*self, Filter::Not(&Filter::InZone(Zone::Hand)))
    }

    /// Whether this filter includes a comparison that can rule out values of the X of a spell
    /// being cast: an upper limit, a lower limit ([`Filter::has_mana_value_floor`]), one mana value ([`Filter::is_mana_value_of_that_spell`],
    /// [`Filter::is_of_chosen_mana_value`]), or every odd or every even one
    /// ([`Filter::has_mana_value_parity`]).
    pub fn has_cast_mana_value_limit(&self) -> bool {
        self.is_mana_value_of_that_spell()
            || self.is_of_chosen_mana_value()
            || self.has_mana_value_parity()
            || self.has_mana_value_floor()
            || matches!(
                self,
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: crate::effect::Comparison::MoreThan,
                    value: StatValue::Amount(_),
                }
            )
            || if let Filter::All(filters) | Filter::AnyOf(filters) = self {
                filters.iter().any(Self::has_cast_mana_value_limit)
            } else {
                false
            }
    }

    /// Whether this compares a mana value with a lower limit, as "with mana value 3 or less" does,
    /// itself or as a part of a conjunction or an alternative.
    pub fn has_mana_value_floor(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::has_mana_value_floor)
        } else {
            matches!(
                self,
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: crate::effect::Comparison::AtMost | crate::effect::Comparison::LessThan,
                    value: StatValue::Number(_),
                }
            )
        }
    }

    /// Whether this asks if a mana value is odd or even, as [`super::mana_value_even`] does, itself
    /// or as a part of a conjunction or an alternative.
    pub fn has_mana_value_parity(&self) -> bool {
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Self::has_mana_value_parity)
        } else {
            self.is_mana_value_parity()
        }
    }

    /// Whether this is "with an odd mana value" or "with an even mana value" alone.
    pub const fn is_mana_value_parity(&self) -> bool {
        matches!(
            self,
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: crate::effect::Comparison::Equal,
                value: StatValue::Odd | StatValue::Even,
            }
        )
    }

    /// Whether this is "with mana value equal to the chosen number", itself or in a
    /// conjunction: [`Filter::ChosenNumberIs`] of the mana value alone, which a rule change that
    /// stops spells being cast compares with the mana value a spell would have
    /// ([`crate::Governed::CastSpells`] with [`crate::When::Never`]).
    pub fn is_of_chosen_mana_value(&self) -> bool {
        if let Filter::All(filters) = self {
            filters.iter().any(Self::is_of_chosen_mana_value)
        } else {
            matches!(self, Filter::ChosenNumberIs([Stat::ManaValue]))
        }
    }

    /// Whether this is "of the chosen color", itself or in a conjunction: [`Filter::Chosen`] of
    /// [`crate::ChosenKind::Color`], which a rule change that stops spells being cast compares
    /// with the colors a spell would have ([`crate::Governed::CastSpells`] with
    /// [`crate::When::Never`]).
    pub fn is_of_chosen_color(&self) -> bool {
        if let Filter::All(filters) = self {
            filters.iter().any(Self::is_of_chosen_color)
        } else {
            matches!(self, Filter::Chosen(crate::ChosenKind::Color))
        }
    }

    /// Whether this is "of the chosen type" of a card type, itself or in a conjunction:
    /// [`Filter::Chosen`] of [`crate::ChosenKind::CardType`], which a rule change that stops
    /// spells being cast compares with the card types a spell would have
    /// ([`crate::Governed::CastSpells`] with [`crate::When::Never`]).
    pub fn is_of_chosen_card_type(&self) -> bool {
        if let Filter::All(filters) = self {
            filters.iter().any(Self::is_of_chosen_card_type)
        } else {
            matches!(self, Filter::Chosen(crate::ChosenKind::CardType))
        }
    }

    /// Whether this is "that share a color with the spell most recently cast this turn", itself or
    /// in a conjunction ([`Filter::SharesColorWithLastSpellCast`]), which a rule change that stops
    /// spells being cast compares with the colors a spell would have
    /// ([`crate::Governed::CastSpells`] with [`crate::When::Never`]).
    pub fn is_of_last_spells_color(&self) -> bool {
        if let Filter::All(filters) = self {
            filters.iter().any(Self::is_of_last_spells_color)
        } else {
            matches!(self, Filter::SharesColorWithLastSpellCast)
        }
    }

    /// Visits each zone a spell may be cast from to pass this, as "spells you cast from your
    /// graveyard" asks: [`Filter::InZone`] in the `spells` of a [`crate::Governed::SpellCosts`],
    /// itself, in a conjunction, or as one of the alternatives of "from graveyards or from
    /// exile". `visit` gets the zone and whether it may be any player's. A zone alone means the
    /// caster's own. Beside [`Filter::Owned`] of [`crate::Players::EachPlayer`] it is any
    /// player's, as in "from graveyards".
    pub fn for_each_cast_zone(&self, visit: &mut dyn FnMut(crate::Zone, bool)) {
        fn walk(filter: &Filter, anyones: bool, visit: &mut dyn FnMut(crate::Zone, bool)) {
            if filter.is_cast_from_outside_hand() {
                // Every zone but a hand a spell can be cast from, whoever's. A card in another
                // player's hand reads as [`Zone::Outside`], and a copy of a card defined by name
                // is cast from [`Zone::Nowhere`].
                for zone in [
                    Zone::Library,
                    Zone::Graveyard,
                    Zone::Exile,
                    Zone::Command,
                    Zone::Outside,
                    Zone::Nowhere,
                ] {
                    visit(zone, true);
                }
            } else if let Filter::InZone(zone) = filter {
                visit(*zone, anyones);
            } else if let Filter::All(filters) = filter {
                let anyones = anyones || filters.iter().any(Filter::is_owned_by_anyone);
                filters.iter().for_each(|f| walk(f, anyones, visit));
            } else if let Filter::AnyOf(filters) = filter {
                filters.iter().for_each(|f| walk(f, anyones, visit));
            }
        }
        walk(self, false, visit);
    }

    /// Whether this asks for the zone a spell is cast from ([`Filter::for_each_cast_zone`]).
    pub fn asks_cast_zone(&self) -> bool {
        let mut asks = false;
        self.for_each_cast_zone(&mut |_, _| asks = true);
        asks
    }

    /// Whether this asks if a spell is kicked ([`Filter::WasKicked`]), itself or through a filter it
    /// is made of, as "the first kicked spell you cast each turn" does. It is announced as the
    /// spell is cast, so no face says it.
    pub fn asks_if_kicked(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.asks_if_kicked()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Filter::asks_if_kicked)
        } else {
            matches!(self, Filter::WasKicked)
        }
    }

    /// Whether this asks whether a spell is owned by its caster ([`Filter::OwnedByController`]),
    /// itself or through a filter it is made of, as "spells you cast but don't own" does. Ownership
    /// belongs to the card object being cast, so no face says it.
    pub fn asks_if_owned(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.asks_if_owned()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Filter::asks_if_owned)
        } else {
            matches!(self, Filter::OwnedByController)
        }
    }

    /// Whether this compares a power with a number ([`crate::Stat::Power`]), itself or through a
    /// filter it is made of, as "creature spells you cast with power 4 or greater" does, or the
    /// toughness with the power, as "creature spell you cast with toughness greater than its
    /// power" does.
    pub fn asks_power(&self) -> bool {
        if let Filter::Not(filter) = self {
            filter.asks_power()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().any(Filter::asks_power)
        } else {
            matches!(
                self,
                Filter::Stat {
                    stat: crate::Stat::Power,
                    value: crate::StatValue::Number(_),
                    ..
                } | Filter::Stat {
                    stat: crate::Stat::Toughness,
                    value: crate::StatValue::OwnPower,
                    ..
                }
            )
        }
    }

    /// Whether this compares each object with its own power, itself or as a part of a conjunction:
    /// "with toughness greater than its power".
    pub fn compares_with_own_power(&self) -> bool {
        if let Filter::All(filters) = self {
            filters.iter().any(Filter::compares_with_own_power)
        } else {
            matches!(
                self,
                Filter::Stat {
                    value: crate::StatValue::OwnPower,
                    ..
                }
            )
        }
    }

    /// Whether this says only which zones a spell is cast from, and nothing of the spell.
    pub fn is_cast_zone(&self) -> bool {
        if let Filter::All(filters) = self {
            self.asks_cast_zone()
                && (filters.iter()).all(|f| f.is_cast_zone() || f.is_owned_by_anyone())
        } else if let Filter::AnyOf(filters) = self {
            !filters.is_empty() && filters.iter().all(Filter::is_cast_zone)
        } else {
            matches!(self, Filter::InZone(_)) || self.is_cast_from_outside_hand()
        }
    }

    /// Whether this is [`Filter::Owned`] of each player, which makes the zone beside it any
    /// player's ([`Filter::for_each_cast_zone`]).
    pub const fn is_owned_by_anyone(&self) -> bool {
        matches!(self, Filter::Owned(crate::Players::EachPlayer))
    }

    /// Whether this compares a spell with cards that only the matcher of a cast finds outside a
    /// resolution, itself or through a filter it is made of: its name with those of the cards exiled
    /// with the filter's source ([`Filter::SameNameAs`] of [`crate::Objects::ExiledWithThis`]), as
    /// "whenever an opponent casts a Vampire spell with the same name as a card exiled with this
    /// enchantment", or with those of the cards in its caster's graveyard
    /// ([`Filter::names_a_card_in_casters_graveyard`]), its creature types with those of cards
    /// in a graveyard of yours ([`Filter::shares_type_with_graveyard`]), or its color or mana
    /// value with those of the cards exiled with the source ([`Filter::SharesOneOf`]).
    pub const fn compares_with_cards(&self) -> bool {
        if let Filter::SameNameAs(objects) = self {
            matches!(objects, crate::Objects::ExiledWithThis)
                || self.names_a_card_in_casters_graveyard()
        } else if let Filter::Not(filter) = self {
            filter.compares_with_cards()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].compares_with_cards() {
                    return true;
                }
                i += 1;
            }
            false
        } else {
            self.shares_type_with_graveyard().is_some() || self.shares_with_exiled()
        }
    }

    /// Whether this asks an object for a name in common with a card exiled with the filter's source
    /// ([`Filter::SameNameAs`] of [`crate::Objects::ExiledWithThis`]), alone or beside filters that
    /// compare it with no card, as "a land an opponent controls with the same name as the exiled
    /// card". The matcher of an entering permanent reads such a filter as well as that of a cast.
    pub const fn is_named_as_exiled(&self) -> bool {
        if let Filter::All(filters) = self {
            let (mut i, mut named) = (0, false);
            while i < filters.len() {
                if filters[i].is_named_as_exiled() {
                    named = true;
                } else if filters[i].compares_with_cards() {
                    return false;
                }
                i += 1;
            }
            named
        } else {
            matches!(self, Filter::SameNameAs(crate::Objects::ExiledWithThis))
        }
    }

    /// Whether this is "a spell with the same name as a card in their graveyard", where "their" is
    /// the player who casts the spell: [`Filter::SameNameAs`] of every card in the graveyard of
    /// [`crate::Players::ThatPlayer`]. Only the matcher of a cast reads it.
    pub const fn names_a_card_in_casters_graveyard(&self) -> bool {
        matches!(
            self,
            Filter::SameNameAs(crate::Objects::InZoneOf {
                zone: crate::Zone::Graveyard,
                players: crate::Players::ThatPlayer,
                filter: Filter::Any,
            })
        )
    }

    /// Which cards in your graveyard this asks an object to share a creature type with
    /// ([`Filter::SharesCreatureTypeWithObjects`]): "a creature spell that doesn't share a creature
    /// type with [...] a creature card in your graveyard", under [`Filter::Not`].
    pub const fn shares_type_with_graveyard(&self) -> Option<Filter> {
        if let Filter::SharesCreatureTypeWithObjects(crate::Objects::InZoneOf {
            zone: crate::Zone::Graveyard,
            players: crate::Players::You,
            filter,
        }) = self
        {
            Some(*filter)
        } else {
            None
        }
    }

    /// The objects a spell must share a card type with to pass this
    /// ([`Filter::SharesCardTypeWith`]), itself or through a filter it is made of. The caller
    /// passes their card types as X.
    pub fn shares_card_type_with(&self) -> Option<crate::Objects> {
        if let Filter::SharesCardTypeWith(objects) = self {
            Some(**objects)
        } else if let Filter::Not(filter) = self {
            filter.shares_card_type_with()
        } else if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            filters.iter().find_map(Filter::shares_card_type_with)
        } else {
            None
        }
    }

    /// Whether every spell this accepts has a target: it is [`Filter::Targets`], or a conjunction
    /// with one.
    pub const fn needs_a_target(&self) -> bool {
        if let Filter::All(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].needs_a_target() {
                    return true;
                }
                i += 1;
            }
        }
        matches!(self, Filter::Targets { .. })
    }

    /// Whether this asks what a spell or ability targets ([`Filter::Targets`]), itself or
    /// through a filter it is made of. The caller passes the slot of the filter's source as
    /// X, for "this creature".
    pub const fn reads_spell_targets(&self) -> bool {
        match self {
            Filter::Targets { .. } => true,
            Filter::Not(filter) => filter.reads_spell_targets(),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                let mut i = 0;
                while i < filters.len() {
                    if filters[i].reads_spell_targets() {
                        return true;
                    }
                    i += 1;
                }
                false
            }
            Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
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
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Whose(_)
            | Filter::Owned(_)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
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
            | Filter::Past(_)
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
            | Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::LastCardDrawnThisTurn
            | Filter::TargetedByAbilityOf(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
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
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::InZone(_) => false,
        }
    }
}
