//! The prompts whose numbers say more than how many to pick: a source of damage, the dice of a roll, a
//! sticker, a base power and toughness, and piles of permanents. Each constructor stands beside the
//! method that reads its prompt back.

use super::{CounterKind, PileConsequence, Place, Prompt, Purpose};

/// The stickers a [`Prompt::sticker`] prompt is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StickerAsked {
    /// The kind it must be. None accepts any kind.
    pub kind: Option<crate::StickerKind>,
    /// The highest ticket cost it may have.
    pub cap: u16,
    /// They pay no tickets for it.
    pub free: bool,
    /// They chose the object in the question before this one.
    pub again: bool,
}

/// Which part of the damage dealt at one time a [`Prompt::damage_share`] prompt is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageSharePart {
    /// What the object the question is about would deal.
    From,
    /// What the permanent the question is about would be dealt.
    To,
    /// What this player would be dealt.
    ToPlayer(crate::ids::Seat),
}

impl Prompt {
    /// A choice of a damage source. The count holds the color words after text changes,
    /// or the type mask with the high bit set. Zero asks for any source.
    pub fn damage_source(filter: crate::Filter, words: &crate::Words) -> Prompt {
        let restriction = if let crate::Filter::ColorWords(colors) = filter {
            u16::from(colors.read(words).0)
        } else if let crate::Filter::Types(types) = filter {
            types.0 | Self::SOURCE_TYPES
        } else {
            0
        };
        Self::new(Purpose::DamageSource).count(restriction)
    }

    const SOURCE_TYPES: u16 = 1 << 15;

    /// The color or type that qualifies the source in the question.
    pub fn source_restriction(self) -> Option<crate::Filter> {
        if self.purpose != Purpose::DamageSource || self.count == 0 {
            None
        } else if self.count & Self::SOURCE_TYPES != 0 {
            Some(crate::Filter::Types(crate::Types(
                self.count & !Self::SOURCE_TYPES,
            )))
        } else {
            Some(crate::Filter::Colors(crate::Colors(
                u8::try_from(self.count).ok()?,
            )))
        }
    }

    /// Whether to prevent `count` of the damage a source would deal to `player`
    /// ([`Purpose::MayPrevent`]): the most is one more than their seat.
    pub const fn may_prevent(player: crate::ids::Seat, count: u16) -> Prompt {
        Self::new(Purpose::MayPrevent)
            .count(count)
            .most(player as u16 + 1)
    }

    /// The player a [`Purpose::MayPrevent`] prompt prevents damage to, or `None` for any other
    /// ([`Prompt::may_prevent`]).
    pub fn prevents_damage_to(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::MayPrevent {
            return None;
        }
        let seat = self.most.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(crate::ids::Seat::try_new)
    }

    const REDIRECTS: u16 = 1 << 8;

    /// How much of the `amount` damage of `part` to prevent, or to deal to something else if the
    /// effect `redirects` it ([`Purpose::DamageShare`]). The most says which part, a player as 2
    /// more than their seat.
    pub const fn damage_share(part: DamageSharePart, redirects: bool, amount: u16) -> Prompt {
        let part = match part {
            DamageSharePart::From => 0,
            DamageSharePart::To => 1,
            DamageSharePart::ToPlayer(player) => player as u16 + 2,
        };
        let redirects = if redirects { Self::REDIRECTS } else { 0 };
        Self::new(Purpose::DamageShare)
            .count(amount)
            .most(part | redirects)
    }

    /// The part of the damage a [`Prompt::damage_share`] prompt is about and whether the effect
    /// redirects it, or `None` for any other purpose.
    pub fn damage_share_of(self) -> Option<(DamageSharePart, bool)> {
        if self.purpose != Purpose::DamageShare {
            return None;
        }
        let part = match self.most & !Self::REDIRECTS {
            0 => DamageSharePart::From,
            1 => DamageSharePart::To,
            seat => {
                let seat = u8::try_from(seat - 2).ok()?;
                DamageSharePart::ToPlayer(crate::ids::Seat::try_new(seat)?)
            }
        };
        Some((part, self.most & Self::REDIRECTS != 0))
    }

    /// The roll to ignore of the dice `roller` rolled ([`Purpose::IgnoreDie`]): the most is one more
    /// than their seat.
    pub const fn ignore_die(roller: crate::ids::Seat) -> Prompt {
        Self::new(Purpose::IgnoreDie).most(roller as u16 + 1)
    }

    /// The player whose dice a [`Purpose::IgnoreDie`] prompt offers, or `None` for any other
    /// ([`Prompt::ignore_die`]).
    pub fn die_roller(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::IgnoreDie {
            return None;
        }
        let seat = self.most.checked_sub(1)?;
        u8::try_from(seat).ok().and_then(crate::ids::Seat::try_new)
    }

    /// Which sticker of `kind`, or of any kind, to put on an object, of those that cost at most
    /// `cap` tickets ([`Purpose::ChooseSticker`]). `free` says that they pay no tickets, so `cap` is
    /// the effect's and not the tickets they have. `again` says that they chose the object in the
    /// question before this one, and may go back to it.
    pub const fn sticker(
        kind: Option<crate::StickerKind>,
        cap: u16,
        free: bool,
        again: bool,
    ) -> Prompt {
        let kind = match kind {
            Some(kind) => kind as u16 + 1,
            None => 0,
        };
        Self::new(Purpose::ChooseSticker)
            .count(cap)
            .most(kind | (free as u16) << 3 | (again as u16) << 4)
    }

    /// What a [`Prompt::sticker`] prompt asks for, or `None` for any other purpose.
    pub fn sticker_asked(self) -> Option<StickerAsked> {
        (self.purpose == Purpose::ChooseSticker).then(|| StickerAsked {
            kind: (usize::from(self.most & 7).checked_sub(1))
                .and_then(|kind| crate::StickerKind::ALL.get(kind).copied()),
            cap: self.count,
            free: self.most & 8 != 0,
            again: self.most & 16 != 0,
        })
    }

    /// The die whose result to change for `payment` ([`Purpose::AdjustDie`]), of results raised by
    /// `raise`. The count is the life to pay, or above any amount of life the place of the counter's
    /// kind in [`CounterKind::ALL`].
    pub const fn adjust_die(payment: crate::DieAdjustmentPayment, raise: u16) -> Prompt {
        let count = match payment {
            crate::DieAdjustmentPayment::Life(n) => n as u16,
            crate::DieAdjustmentPayment::RemoveCounter(kind) => Self::A_COUNTER + kind as u16,
        };
        Self::new(Purpose::AdjustDie).count(count).most(raise)
    }

    const A_COUNTER: u16 = 1 << 8;

    /// What a [`Purpose::AdjustDie`] prompt offers to pay, or `None` for any other
    /// ([`Prompt::adjust_die`]).
    pub fn adjusts_die_for(self) -> Option<crate::DieAdjustmentPayment> {
        if self.purpose != Purpose::AdjustDie {
            return None;
        }
        match self.count.checked_sub(Self::A_COUNTER) {
            Some(place) => (CounterKind::ALL.get(usize::from(place)))
                .map(|&kind| crate::DieAdjustmentPayment::RemoveCounter(kind)),
            None => Some(crate::DieAdjustmentPayment::Life(
                u8::try_from(self.count).ok()?,
            )),
        }
    }

    /// Whether a die's result is exchanged with a base power of `power` or a base toughness of
    /// `toughness` ([`Purpose::ExchangeBaseStat`]): the count and the most, each offset so that a
    /// number below 0 fits, and held at the ends of that range.
    pub fn exchange_base_stat(power: i64, toughness: i64) -> Prompt {
        let offset = |stat: i64| {
            let stat = stat.clamp(-Self::STAT_OFFSET, Self::STAT_OFFSET - 1);
            u16::try_from(stat + Self::STAT_OFFSET).unwrap_or(0)
        };
        Self::new(Purpose::ExchangeBaseStat)
            .count(offset(power))
            .most(offset(toughness))
    }

    const STAT_OFFSET: i64 = 1 << 15;

    /// The base power and base toughness that a [`Purpose::ExchangeBaseStat`] prompt offers, or
    /// `None` for any other ([`Prompt::exchange_base_stat`]).
    pub fn exchanged_base_stats(self) -> Option<[i64; 2]> {
        (self.purpose == Purpose::ExchangeBaseStat)
            .then(|| [self.count, self.most].map(|stat| i64::from(stat) - Self::STAT_OFFSET))
    }

    /// The pick of up to one of the chooser's permanents to tap for `player` ("for each
    /// opponent, tap up to one untapped creature you control"): the count is one more than their
    /// seat, and both places are the battlefield, which tells it from every other choice.
    pub const fn tap_for_player(player: crate::ids::Seat) -> Prompt {
        Self::new(Purpose::Choose)
            .count(player as u16 + 1)
            .most(1)
            .places(Place::Battlefield, Place::Battlefield)
    }

    /// The player a [`Prompt::tap_for_player`] pick is for, or `None` for another prompt.
    pub fn tapped_for(self) -> Option<crate::ids::Seat> {
        let tap = self.purpose == Purpose::Choose
            && self.places == [Place::Battlefield, Place::Battlefield];
        let seat = u8::try_from(self.count.checked_sub(1)?).ok()?;
        crate::ids::Seat::try_new(seat).filter(|_| tap)
    }

    /// The choice of one of two piles of permanents `player` controls, `count` in all
    /// ([`Purpose::ChooseRevealedPile`]): the most is one more than their seat, which tells it from
    /// a choice of cards on top of a library.
    pub const fn pile_of_permanents(player: crate::ids::Seat, count: u16) -> Prompt {
        Self::new(Purpose::ChooseRevealedPile)
            .count(count)
            .most(player as u16 + 1)
    }

    /// This prompt, asked once the players in `seats`, one bit for each seat, have separated
    /// permanents into piles. The question holds their first piles, and every seat's view shows
    /// both piles of each (see CR 700.3a). A question about piles asks no mana, so the seats are
    /// held as the generic mana of `cost`.
    #[must_use]
    pub const fn after_piles(self, seats: u8) -> Prompt {
        self.cost(crate::ManaCost::generic(seats))
    }

    /// The seats whose piles are made ([`Prompt::after_piles`]): none for any other question.
    pub fn piles_made(self) -> u8 {
        if matches!(
            self.purpose,
            Purpose::SeparateRevealed | Purpose::ChooseRevealedPile | Purpose::Choose
        ) {
            self.cost.generic
        } else {
            0
        }
    }

    /// The low byte of `most` holds the seat plus one. A seat fits in a byte, so
    /// the high byte can describe the choice without growing every decision.
    #[must_use]
    pub const fn with_pile_consequence(mut self, consequence: PileConsequence) -> Self {
        self.most = u16::from_le_bytes([self.most.to_le_bytes()[0], consequence as u8]);
        self
    }

    /// The instruction for this pile, absent for library cards and combat labels.
    pub fn pile_consequence(self) -> Option<PileConsequence> {
        use PileConsequence::{Attack, Block, Destroy, Sacrifice};
        self.separated_permanents_of()?;
        [Sacrifice, Destroy, Attack, Block]
            .into_iter()
            .find(|&effect| effect as u8 == self.most.to_le_bytes()[1])
    }

    /// The choice of a label for the attacker in the slot numbered `attacker`, between the "left"
    /// and the "right" pile of `player`'s creatures ([`crate::LeftRight::LabelAttackers`]): a
    /// [`Prompt::pile_of_permanents`] whose count is the attacker's slot.
    pub const fn label_for_attacker(player: crate::ids::Seat, attacker: u16) -> Prompt {
        Self::pile_of_permanents(player, attacker).places(Place::LeftPile, Place::RightPile)
    }

    /// The number of the slot of the attacker a [`Prompt::label_for_attacker`] is about, or `None`
    /// for any other prompt.
    pub fn labelled_attacker(self) -> Option<u16> {
        (self.purpose == Purpose::ChooseRevealedPile && self.labels_piles()).then_some(self.count)
    }

    /// Whether both of its piles lie face down and one of them is to be exiled, the other to be
    /// searched (Phyrexian Portal). The rules say so with a place of exile for both piles.
    pub fn exiles_a_pile(self) -> bool {
        self.places == [Place::Exile, Place::Exile]
    }

    /// Whether its two piles are labelled "left" and "right".
    pub fn labels_piles(self) -> bool {
        self.places == [Place::LeftPile, Place::RightPile]
    }

    /// The player whose permanents a [`Purpose::ChooseRevealedPile`] prompt separates, or `None`
    /// for one about cards ([`Prompt::pile_of_permanents`]).
    pub fn separated_permanents_of(self) -> Option<crate::ids::Seat> {
        if self.purpose != Purpose::ChooseRevealedPile {
            return None;
        }
        crate::ids::Seat::try_new(self.most.to_le_bytes()[0].checked_sub(1)?)
    }
}
