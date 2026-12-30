//! [`PlayerRules`]: what a static ability or effect changes about the players themselves, as
//! "Your life total can't change" or "You have hexproof".

use crate::characteristics::Colors;
use crate::mana::ManaColor;

#[cfg(doc)]
use super::Governed;

/// What a [`Governed::Player`] changes about the players it applies to, one bit for each.
///
/// Bits 0 to 15 are the constants below (bits 5 to 9 the colors of hexproof). Bits 16 to 21 and
/// 22 to 27 say what happens to mana the player would lose as a step or phase ends
/// ([`PlayerRules::unspent_mana`]). Bit 28 is protection from opponents, bit 29 is
/// activating exhaust abilities again, bit 30 is looking at opponents' face-down creatures,
/// bit 31 is not losing for having no life, bit 32 is foretelling on any player's turn,
/// bit 33 is being dealt damage as though its source had infect, bit 34 is playing with your hand
/// revealed, bit 35 is being unable to draw cards, bit 38 is being unable to lose life, bit 39 is
/// damage not causing loss of life, bit 40 is losing life for unspent mana that is lost, and bit 41 is
/// being unable to become the monarch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlayerRules(u64);

/// Where the bits of [`PlayerRules::keeps_unspent_mana`] begin, one per [`ManaColor`].
const KEPT_SHIFT: u32 = 16;
/// Where the bits of [`PlayerRules::unspent_mana_becomes`] begin, one per [`ManaColor`].
const BECOMES_SHIFT: u32 = KEPT_SHIFT + 6;
/// A bit for each [`ManaColor`].
const KINDS: u64 = 0b11_1111;

/// What happens to the mana a player would lose as a step or phase ends, one bit per
/// [`ManaColor`] in each set ([`PlayerRules::unspent_mana`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UnspentMana {
    kept: u8,
    becomes: u8,
}

impl UnspentMana {
    /// What the rules do with mana lost to an effect, when no step or phase ends: those that replace the
    /// loss alone, "if you would lose unspent mana, that mana becomes colorless instead".
    #[must_use]
    pub const fn replaced(self) -> UnspentMana {
        UnspentMana {
            kept: 0,
            becomes: self.becomes,
        }
    }

    /// Whether every kind of mana empties as usual.
    pub const fn is_empty(self) -> bool {
        self.kept == 0 && self.becomes == 0
    }

    /// Both sets' changes.
    #[must_use]
    pub const fn union(self, other: UnspentMana) -> UnspentMana {
        UnspentMana {
            kept: self.kept | other.kept,
            becomes: self.becomes | other.becomes,
        }
    }

    /// What unspent mana of `color` is once the step ends: still `color` if the player doesn't
    /// lose that kind, else the kind it becomes instead, or `None` if it is lost. Mana that isn't
    /// lost is not replaced. Where effects name several kinds for it to become, the player would
    /// choose one ([CR 616.1]); this takes the first in [`ManaColor::ALL`]'s order.
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    pub fn after(self, color: ManaColor) -> Option<ManaColor> {
        let named = |set: u8, color: ManaColor| set & (1 << color.index()) != 0;
        if named(self.kept, color) {
            return Some(color);
        }
        (ManaColor::ALL.into_iter()).find(|&other| named(self.becomes, other))
    }
}

impl PlayerRules {
    /// "Your life total can't change": the players can't gain life ([CR 119.7]) and can't lose
    /// life ([CR 119.8]): "If an effect says that a player can't lose life, that player can't
    /// make an exchange such that the player's life total would become lower ... In addition, a
    /// cost that involves having that player pay life can't be paid." Damage is still dealt to
    /// them.
    ///
    /// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
    /// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
    pub const LIFE_CANT_CHANGE: PlayerRules = PlayerRules(1 << 0);
    /// "You gain protection from everything" ([CR 702.16j]): "A permanent or player with
    /// protection from everything has protection from each object regardless of that object's
    /// characteristic values. Such a permanent or player can't be targeted by spells or
    /// abilities and can't be enchanted by Auras. ... All damage that would be dealt to such a
    /// permanent or player is prevented."
    ///
    /// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
    pub const PROTECTION_FROM_EVERYTHING: PlayerRules = PlayerRules(1 << 1);

    /// "You have no maximum hand size" (see CR 514.1).
    pub const NO_MAXIMUM_HAND_SIZE: PlayerRules = PlayerRules(1 << 2);

    /// "Can't draw more than one card each turn", as "Each opponent can't draw more than one
    /// card each turn." says: once a player has drawn a card this turn, each further draw of
    /// theirs can't happen. The cards counted include those drawn before the change began, and
    /// a replaced draw drew no card, so it is not counted. A draw that can't happen can't be
    /// replaced either (see CR 614.17c).
    pub const ONE_DRAW_EACH_TURN: PlayerRules = PlayerRules(1 << 3);

    /// "You have hexproof" (CR 702.11c).
    pub const HEXPROOF: PlayerRules = PlayerRules(1 << 4);
    pub const HEXPROOF_FROM_WHITE: PlayerRules = Self::hexproof_from(Colors::WHITE);
    pub const HEXPROOF_FROM_BLUE: PlayerRules = Self::hexproof_from(Colors::BLUE);
    pub const HEXPROOF_FROM_BLACK: PlayerRules = Self::hexproof_from(Colors::BLACK);
    pub const HEXPROOF_FROM_RED: PlayerRules = Self::hexproof_from(Colors::RED);
    pub const HEXPROOF_FROM_GREEN: PlayerRules = Self::hexproof_from(Colors::GREEN);

    /// "Can't gain life" ([CR 119.7]): "If an effect says that a player can't gain life, that
    /// player can't make an exchange such that the player's life total would become higher ...
    /// In addition, a cost that involves having that player gain life can't be paid, and a
    /// replacement effect that would replace a life gain event affecting that player won't do
    /// anything." Spells and abilities that would have the player gain life still resolve,
    /// without the gain. A static ability says it of players while its source is on the
    /// battlefield (Rampaging Ferocidon's "Players can't gain life."), and a resolving effect
    /// for a turn or for the rest of the game (Stigma Lasher, Screaming Nemesis).
    ///
    /// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
    pub const CANT_GAIN_LIFE: PlayerRules = PlayerRules(1 << 10);

    /// "You may look at the top card of your library any time" ([CR 401.5]): "Some effects ...
    /// say that a player may look at the top card of their library. If the top card of the
    /// player's library changes while a spell is being cast, the new top card won't be revealed
    /// and can't be looked at until the spell becomes cast". As Augur of Autumn, Mystic Forge,
    /// Bolas's Citadel and Courser of Kruphix say it.
    ///
    /// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
    pub const LOOK_AT_TOP_OF_LIBRARY: PlayerRules = PlayerRules(1 << 11);

    /// "You may look at face-down creatures your opponents control any time", which lifts a
    /// prohibition ([CR 708.5]): "You can’t look at face-down cards in any other zone or
    /// face-down spells or permanents controlled by another player." It covers creatures on the
    /// battlefield, and no spells. What the player has seen stays known to them for as long as
    /// the permanent stays face down, after the permission has ended too. As Found Footage and
    /// Lumbering Laundry say it.
    ///
    /// [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
    pub const LOOK_AT_OPPONENTS_FACE_DOWN: PlayerRules = PlayerRules(1 << 30);

    /// "Play with the top card of your library revealed" ([CR 401.5]): "Some effects tell a
    /// player to play with the top card of their library revealed ... If the top card of the
    /// player's library changes while a spell is being cast, the new top card won't be
    /// revealed and can't be looked at until the spell becomes cast". As Courser of Kruphix,
    /// Oracle of Mul Daya and Future Sight say it.
    ///
    /// [CR 401.5]: https://yawgatog.com/resources/magic-rules/#R4015
    pub const TOP_CARD_REVEALED: PlayerRules = PlayerRules(1 << 12);

    /// "You can't lose the game": neither a state-based action ([CR 104.3b]): "If a player's
    /// life total is 0 or less, that player loses the game the next time a player would
    /// receive priority." nor an effect ([CR 104.3e]): "An effect may state that a player
    /// loses the game." makes the player lose. A concession still works ([CR 104.3a]):
    /// "A player who concedes leaves the game immediately." As Platinum Angel, Lich's Mastery
    /// and Angel's Grace say it.
    ///
    /// [CR 104.3a]: https://yawgatog.com/resources/magic-rules/#R1043a
    ///
    /// [CR 104.3b]: https://yawgatog.com/resources/magic-rules/#R1043b
    /// [CR 104.3e]: https://yawgatog.com/resources/magic-rules/#R1043e
    pub const CANT_LOSE_GAME: PlayerRules = PlayerRules(1 << 13);

    /// "You can't win the game": an effect that says the player wins ([CR 104.2b]): "An effect
    /// may state that a player wins the game." does nothing, though a player whose opponents
    /// have all left still wins ([CR 104.2a]): "This happens immediately and overrides all
    /// effects that would preclude that player from winning the game." As Platinum Angel,
    /// Angel's Grace and Abyssal Persecutor say it.
    ///
    /// [CR 104.2a]: https://yawgatog.com/resources/magic-rules/#R1042a
    /// [CR 104.2b]: https://yawgatog.com/resources/magic-rules/#R1042b
    pub const CANT_WIN_GAME: PlayerRules = PlayerRules(1 << 14);

    /// "You have shroud" ([CR 702.18a]): "This permanent or player can't be the target of
    /// spells or abilities." As True Believer and Ivory Mask say it.
    ///
    /// [CR 702.18a]: https://yawgatog.com/resources/magic-rules/#R70218a
    pub const SHROUD: PlayerRules = PlayerRules(1 << 15);

    /// "You have protection from each of your opponents" ([CR 702.16k]): "A permanent or player
    /// with protection from a specific player has protection from each object that player
    /// controls and protection from each object that player owns not controlled by another
    /// player, regardless of that object’s characteristic values." The player can't be targeted
    /// by an opponent's spells and abilities or enchanted by their Auras, and damage from
    /// sources an opponent controls is prevented. Nothing else changes, so an opponent's
    /// creatures may attack the player, and the player loses life as an opponent's effect says.
    /// Absolute Virtue says it.
    ///
    /// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
    pub const PROTECTION_FROM_OPPONENTS: PlayerRules = PlayerRules(1 << 28);

    /// "You may activate exhaust abilities as though they haven't been activated"
    /// ([CR 702.177b]): "Such an effect allows that action only if you haven't begun to activate
    /// an exhaust ability this turn." The static ability that makes it says so in its condition,
    /// with [`crate::Tally::ExhaustActivations`], as Elvish Refueler's does.
    ///
    /// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
    pub const ACTIVATE_EXHAUST_AGAIN: PlayerRules = PlayerRules(1 << 29);

    /// "You don't lose the game for having 0 or less life": only that state-based action
    /// ([CR 704.5a]): "If a player has 0 or less life, that player loses the game." does nothing.
    /// The player still loses for any other reason, such as a draw from an empty library, ten
    /// poison counters or an effect that says so, which is where it differs from
    /// [`PlayerRules::CANT_LOSE_GAME`]. They may pay life only down to 0 ([CR 119.4]): "the
    /// player may do so only if their life total is greater than or equal to the amount of the
    /// payment."
    ///
    /// [CR 704.5a]: https://yawgatog.com/resources/magic-rules/#R7045a
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    pub const DONT_LOSE_AT_ZERO_LIFE: PlayerRules = PlayerRules(1 << 31);

    /// "Foretelling cards from your hand ... can be done on any player's turn", which lifts "during
    /// their turn" from the special action ([CR 116.2h]): "A player may take this action any time
    /// they have priority during their turn." The player still needs priority. Cosmos Charger.
    ///
    /// [CR 116.2h]: https://yawgatog.com/resources/magic-rules/#R1162h
    pub const FORETELL_ANY_TURN: PlayerRules = PlayerRules(1 << 32);

    /// "All damage is dealt to you as though its source had infect" ([CR 120.3b]): "Damage dealt
    /// to a player by a source with infect causes that source’s controller to give the player
    /// that many poison counters." Damage dealt to the player causes no loss of life and instead
    /// gives that many poison counters.
    ///
    /// [CR 120.3b]: https://yawgatog.com/resources/magic-rules/#R1203b
    pub const DAMAGE_AS_INFECT: PlayerRules = PlayerRules(1 << 33);

    /// "All damage is dealt as though its source had wither", of the damage dealt to creatures these
    /// players control ([CR 120.3d]): "Damage dealt to a creature by a source with wither and/or
    /// infect causes that source’s controller to put that many -1/-1 counters on that creature." For
    /// every player it is all damage, since a creature always has a controller and wither changes
    /// no other damage. The source may be in any zone (see CR 702.80c).
    ///
    /// [CR 120.3d]: https://yawgatog.com/resources/magic-rules/#R1203d
    pub const DAMAGE_AS_WITHER: PlayerRules = PlayerRules(1 << 36);

    /// "Play with your hand revealed" ([CR 701.20a]): "To reveal a card, show that card to all
    /// players for a brief time." Every player sees each card in the hand for as long as the rule
    /// lasts, and each card put there later. As Telepathy says of your opponents.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    pub const HAND_REVEALED: PlayerRules = PlayerRules(1 << 34);

    /// "[Player] reveals each card they draw" ([CR 701.20a]): every player sees each card as it is
    /// drawn, before the next one is. A card put into the hand another way is not revealed. As
    /// Booby Trap says of the chosen player.
    ///
    /// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
    pub const DRAWS_REVEALED: PlayerRules = PlayerRules(1 << 37);

    /// "Players can't draw cards": no draw can happen, and a draw that can't happen can't be
    /// replaced either (see CR 614.17c).
    pub const CANT_DRAW_CARDS: PlayerRules = PlayerRules(1 << 35);

    /// "Players can't lose life" ([CR 119.8]): "If an effect says that a player can't lose life,
    /// that player can't make an exchange such that the player's life total would become lower ...
    /// In addition, a cost that involves having that player pay life can't be paid." Damage is still
    /// dealt to them, and they can still gain life, unlike [`PlayerRules::LIFE_CANT_CHANGE`].
    ///
    /// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
    pub const CANT_LOSE_LIFE: PlayerRules = PlayerRules(1 << 38);

    /// "Damage dealt to the affected player does not cause life loss", as Archon of Coronation
    /// says: the loss that damage results in (see [CR 120.3a]) does not happen. The damage is
    /// still dealt, and the player can still pay life and lose it in other ways, unlike with
    /// [`PlayerRules::CANT_LOSE_LIFE`].
    ///
    /// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
    pub const NO_LIFE_LOSS_FROM_DAMAGE: PlayerRules = PlayerRules(1 << 39);

    /// "A player losing unspent mana causes that player to lose that much life", whether a step or
    /// phase ends ([CR 106.4]) or an effect has them lose it. The life is lost at the same time as the
    /// mana, and it isn't damage. Mana that stays, or becomes another color instead, isn't lost.
    /// Several such rules make no difference: the player loses the life once. Yurlok of Scorch
    /// Thrash.
    ///
    /// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
    pub const UNSPENT_MANA_LOSES_LIFE: PlayerRules = PlayerRules(1 << 40);

    /// "You can't become the monarch" (Jared Carthalion, True Heir). Checked where a designation
    /// is taken, so combat damage dealt to the monarch doesn't make them the monarch either, and
    /// nothing happens to a monarch already chosen
    /// ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)): "When a rule or effect
    /// allows or directs something to happen, and another effect states that it can't happen,
    /// the “can't” effect takes precedence."
    pub const CANT_BECOME_MONARCH: PlayerRules = PlayerRules(1 << 41);

    /// "You have hexproof from [color]" for each supplied color.
    pub const fn hexproof_from(colors: Colors) -> PlayerRules {
        PlayerRules(((colors.0 & 0x1f) as u64) << 5)
    }

    /// The colors these rules give a player hexproof from.
    pub const fn hexproof_colors(self) -> Colors {
        Colors(((self.0 >> 5) & 0x1f) as u8)
    }

    /// "You don't lose unspent [color] mana as steps and phases end" ([CR 500.5]): "Then any
    /// unspent mana left in a player's mana pool empties." The mana of this kind stays instead,
    /// as The Last Agni Kai's red mana does. [`PlayerRules::union`] names several kinds.
    ///
    /// [CR 500.5]: https://yawgatog.com/resources/magic-rules/#R5005
    pub const fn keeps_unspent_mana(color: ManaColor) -> PlayerRules {
        PlayerRules(1 << (KEPT_SHIFT + color as u32))
    }

    /// "If you would lose unspent mana, that mana becomes [color] instead", as Ozai, the Phoenix
    /// King says: a replacement effect ([CR 614.1a]): "Effects that use the word "instead" are
    /// replacement effects." It keeps whatever restricts the mana.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn unspent_mana_becomes(color: ManaColor) -> PlayerRules {
        PlayerRules(1 << (BECOMES_SHIFT + color as u32))
    }

    /// What these rules do with mana the player would lose as a step or phase ends.
    pub const fn unspent_mana(self) -> UnspentMana {
        UnspentMana {
            kept: ((self.0 >> KEPT_SHIFT) & KINDS) as u8,
            becomes: ((self.0 >> BECOMES_SHIFT) & KINDS) as u8,
        }
    }

    /// Both sets' changes.
    #[must_use]
    pub const fn union(self, other: PlayerRules) -> PlayerRules {
        PlayerRules(self.0 | other.0)
    }

    /// Whether it makes any change `other` makes.
    pub const fn intersects(self, other: PlayerRules) -> bool {
        self.0 & other.0 != 0
    }

    /// The bits of its changes.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Whether it makes every change `other` makes.
    pub const fn contains(self, other: PlayerRules) -> bool {
        self.0 & other.0 == other.0
    }
}
