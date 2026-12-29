//! Ninjutsu and cycling, including typecycling: the abilities a card has in its owner's hand.

use super::{
    Ability, AbilityKind, Amount, Attacking, Behavior, Cost, CostAction, CostPart, Effect, Filter,
    Found, ManaCost, Objects, OfKind, Players, PutOnto, Timing, Trigger, TypecyclingSearch, Types,
    Zone, ZoneSet, is_typecycling_type,
};

/// Ninjutsu's cost apart from its mana (CR 702.49a): "Reveal this card from your hand, Return
/// an unblocked attacking creature you control to its owner's hand".
static NINJUTSU_PARTS: [CostPart; 2] = [
    CostPart::This(CostAction::Reveal),
    CostPart::return_to_hand(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Unblocked,
        Filter::Attacking,
        Filter::Whose(&Players::You),
    ])),
];

/// Ninjutsu's effect (CR 702.49a): "Put this card onto the battlefield from your hand tapped
/// and attacking", attacking what the returned creature attacked (CR 702.49c).
static NINJUTSU_ENTERS: Effect = Effect::PutOntoBattlefield(&NINJUTSU_ONTO);
const NINJUTSU_ONTO: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: true,
    linked: false,
    attacking: Some(Attacking::WhatCostAttacked),
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

impl Ability {
    /// Ninjutsu ([CR 702.49a]): "Ninjutsu is an activated ability that functions only while
    /// the card with ninjutsu is in a player's hand. “Ninjutsu [cost]” means “[Cost], Reveal
    /// this card from your hand, Return an unblocked attacking creature you control to its
    /// owner's hand: Put this card onto the battlefield from your hand tapped and attacking.”"
    /// It can be activated whenever its controller could cast an instant, but no creature is
    /// unblocked until blockers are declared.
    ///
    /// [CR 702.49a]: https://yawgatog.com/resources/magic-rules/#R70249a
    pub const fn ninjutsu(mana: ManaCost) -> Ability {
        Ability::activated(Cost::of(mana, &NINJUTSU_PARTS))
            .in_zones(ZoneSet::of(Zone::Hand))
            .effect(&NINJUTSU_ENTERS)
    }

    /// Commander ninjutsu ([CR 702.49d]): "Commander ninjutsu is a variant of the ninjutsu
    /// ability that also functions while the card with commander ninjutsu is in the command
    /// zone. “Commander ninjutsu [cost]” means “[Cost], Reveal this card from your hand or from
    /// the command zone, Return an unblocked attacking creature you control to its owner's hand:
    /// Put this card onto the battlefield from your hand or the command zone tapped and
    /// attacking.”"
    ///
    /// [CR 702.49d]: https://yawgatog.com/resources/magic-rules/#R70249d
    pub const fn commander_ninjutsu(mana: ManaCost) -> Ability {
        Ability::activated(Cost::of(mana, &NINJUTSU_PARTS))
            .in_zones(ZoneSet::of(Zone::Hand).union(ZoneSet::of(Zone::Command)))
            .effect(&NINJUTSU_ENTERS)
    }

    /// Whether this ability is ninjutsu ([`Ability::ninjutsu`]) or commander ninjutsu
    /// ([`Ability::commander_ninjutsu`]), whatever its mana.
    pub fn is_ninjutsu(&self) -> bool {
        let hand = ZoneSet::of(Zone::Hand);
        let hand_or_command = hand.union(ZoneSet::of(Zone::Command));
        self.kind() == AbilityKind::Activated
            && (self.zones() == hand || self.zones() == hand_or_command)
            && matches!(self.timing(), Timing::Instant)
            && self.targets().is_empty()
            && self.cost().parts() == NINJUTSU_PARTS.as_slice()
            && matches!(
                self.body(),
                Behavior::Data(Effect::PutOntoBattlefield(onto)) if **onto == NINJUTSU_ONTO
            )
    }

    /// Whether this ability is commander ninjutsu ([`Ability::commander_ninjutsu`]), whatever its
    /// mana.
    pub fn is_commander_ninjutsu(&self) -> bool {
        self.is_ninjutsu() && self.zones().contains(Zone::Command)
    }

    /// Cycling ([CR 702.29a](https://yawgatog.com/resources/magic-rules/#R70229a)): "Cycling
    /// is an activated ability that functions only while the card with cycling is in a
    /// player's hand. 'Cycling [cost]' means '[Cost], Discard this card: Draw a card.'"
    pub const fn cycling(mana: ManaCost) -> Ability {
        Self::cycling_cost(Cost::of(mana, &[CostPart::DISCARD]))
    }

    /// Cycling with a complete activation cost (CR 702.29a). Include
    /// [`CostPart::DISCARD`] as its final part after any other payments. Street Wraith pays
    /// life and Edge of Autumn sacrifices a land.
    pub const fn cycling_cost(cost: Cost) -> Ability {
        assert!(
            matches!(cost.parts().last(), Some(&CostPart::DISCARD)),
            "cycling costs end with discarding this card"
        );
        Self::cycling_ability(
            cost,
            &Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
        )
    }

    /// "When you cycle this card, [effect]" ([CR 702.29c]): "'When you cycle this card' means
    /// 'When you discard this card to pay an activation cost of a cycling ability.' These
    /// abilities trigger from whatever zone the card winds up in after it's cycled." It works
    /// in the graveyard and in exile, where the discarded card is once it has been cycled, and
    /// its effect reads the X paid in the cycling cost as [`Amount::X`]. It triggers as the
    /// cycling ability is activated, so it resolves before the draw; the two are abilities, not
    /// spells, and each resolves if the other is countered. Shark Typhoon's, Decree of
    /// Justice's and Krosan Tusker's.
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    pub const fn when_cycled(effect: &'static Effect) -> Ability {
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(effect)
    }

    /// “[Type]cycling [cost]” ([CR 702.29e]): pay the cost and discard this card to search
    /// for a card of the type named by [`crate::effect::build::typecycling_search`], as in
    /// Generous Ent's forestcycling and Ash Barrens's basic landcycling.
    ///
    /// [CR 702.29e]: https://yawgatog.com/resources/magic-rules/#R70229e
    pub const fn typecycling(mana: ManaCost, search: &'static TypecyclingSearch) -> Ability {
        Self::cycling_ability(Cost::of(mana, &[CostPart::DISCARD]), &search.0)
    }

    const fn cycling_ability(cost: Cost, effect: &'static Effect) -> Ability {
        Ability {
            of_kind: OfKind::Cycling,
            ..Ability::activated(cost)
                .in_zones(ZoneSet::of(Zone::Hand))
                .effect(effect)
        }
    }

    /// Whether this ability is cycling, including typecycling ([CR 702.29f]):
    /// "Typecycling abilities are cycling abilities, and typecycling costs are cycling costs."
    ///
    /// [CR 702.29f]: https://yawgatog.com/resources/magic-rules/#R70229f
    pub const fn is_cycling(&self) -> bool {
        let hand = ZoneSet::of(Zone::Hand);
        matches!(self.of_kind, OfKind::Cycling)
            && self.zones().includes(hand)
            && self.zones().without(hand).is_empty()
            && matches!(self.timing(), Timing::Instant)
            && self.targets().is_empty()
            && (matches!(
                self.body(),
                Behavior::Data(Effect::Draw {
                    player: Players::You,
                    count: Amount::Fixed(1),
                })
            ) || self.typecycling_filter().is_some())
    }

    /// The printed type of a typecycling ability that has passed [`Ability::is_cycling`].
    pub const fn typecycling_filter(&self) -> Option<Filter> {
        match self.body() {
            Behavior::Data(Effect::Search {
                player: Players::You,
                filter,
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
            }) if is_typecycling_type(*filter) => Some(*filter),
            Behavior::Data(_) | Behavior::Custom(_) => None,
        }
    }
}
