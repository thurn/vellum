//! Conditions that Oracle text says in one phrase and that are made of other conditions: "if you
//! attacked this turn", "if you lost life this turn", void and the like.

use super::{Comparison, Condition};
use crate::effect::{Amount, Objects, Players, Span, Tally};
use crate::{Filter, Zone};

impl Condition {
    /// "If there is no monarch" ([CR 726.1](https://yawgatog.com/resources/magic-rules/#R7261)):
    /// "There is no monarch in a game until an effect instructs a player to become the monarch."
    #[allow(non_upper_case_globals, reason = "card files name it as a variant")]
    pub const NoMonarch: Condition = Condition::Not(&Condition::Holds(
        Players::Monarch,
        crate::PlayerDesignation::Monarch,
    ));

    /// "If [this] is in the command zone or on the battlefield", as a triggered eminence ability asks
    /// ([`crate::Ability::eminence`]). A source that has changed zones since is another object
    /// ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)), for which it is false.
    pub const EMINENT: Condition = Condition::Is(
        Objects::This,
        Filter::AnyOf(&[
            Filter::InZone(Zone::Command),
            Filter::InZone(Zone::Battlefield),
        ]),
    );

    /// "If [this] is in the command zone", which an ability that works only there asks as it triggers
    /// and again as it resolves (see CR 603.4). A source that has changed zones since is another
    /// object (see CR 400.7), for which it is false. Oloro, Ageless Ascetic.
    pub const IN_COMMAND_ZONE: Condition =
        Condition::Is(Objects::This, Filter::InZone(Zone::Command));

    /// "You discarded this card this turn", as mayhem asks ([`crate::CostKeyword::Mayhem`]).
    pub const DISCARDED_THIS_TURN: Condition = Condition::YouDiscarded(Objects::This);

    /// "If you've cast another spell this turn", as surge asks of its caster (see
    /// [`crate::CostKeyword::Surge`]): the caster cast at least one spell this turn. It is read
    /// as the spell's costs are proposed, before the spell becomes cast
    /// ([CR 601.2i](https://yawgatog.com/resources/magic-rules/#R6012i)): "Once the steps
    /// described in 601.2a–h are completed, effects that modify the characteristics of the
    /// spell as it's cast are applied, then the spell becomes cast.", so the spell itself is
    /// never counted. It reads the spells-cast tally, kept only in a game with a card that
    /// reads it. Crush of Tentacles and Reckless Bushwhacker ask it.
    pub const CAST_ANOTHER_SPELL_THIS_TURN: Condition = Condition::Compare(
        Amount::SpellsCast(Players::You),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );

    /// "If you attacked this turn", "unless you attacked this turn": at least one of `players`
    /// declared at least one creature as an attacker this turn. A creature put onto the
    /// battlefield attacking never "attacked" for effects ([CR 508.4]): "for the purposes of
    /// trigger events and effects, ... never 'attacked.'" Kept only in a game with a card that
    /// reads it (`vellum_kernel`'s `Count`).
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    #[allow(non_snake_case)]
    pub const fn AttackedThisTurn(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "If you lost life this turn", "an opponent who lost life this turn": at least one of
    /// `players` lost life this turn, to damage, to an effect or by paying it ([CR 119.3]): "If
    /// an effect causes a player to gain life or lose life, that player's life total is adjusted
    /// accordingly." Kept only in a game with a card that reads it (`vellum_kernel`'s
    /// `Count::LifeLost`). Light Up the Stage's spectacle and Bloodchief Ascension ask it of an
    /// opponent; Kaito, Bane of Nightmares counts the opponents it holds for
    /// ([`crate::Amount::PlayersWho`]).
    ///
    /// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
    #[allow(non_snake_case)]
    pub const fn LostLifeThisTurn(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::LifeLost, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "If a permanent left the battlefield under your control this turn" (revolt): for at least
    /// one of `players`, a permanent they controlled moved from the battlefield to another zone
    /// this turn, whatever moved it and wherever it went ([CR 603.6c]): "Leaves-the-battlefield
    /// abilities trigger when a permanent moves from the battlefield to another zone". A permanent
    /// that phases out does not leave ([CR 702.26d]). Kept only in a game with a card that reads it
    /// (`vellum_kernel`'s `TurnFlag::LeftBattlefield`). Fatal Push, Hidden Stockpile and Renegade
    /// Rallier ask it of their controller.
    ///
    /// [CR 603.6c]: https://yawgatog.com/resources/magic-rules/#R6036c
    /// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
    #[allow(non_snake_case)]
    pub const fn PermanentLeftBattlefield(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "If a nonland permanent left the battlefield this turn or a spell was warped this turn"
    /// (void): of every player. Void is an ability word ([CR 207.2c]), which has "no special
    /// rules meaning", so this condition is all that a void ability asks, and the renderer
    /// writes "Void" before an ability that has it. Whether the permanent was a land is read as
    /// it last existed on the battlefield. A warped spell that was countered counts
    /// ([CR 702.185c]): "This means that a spell was cast for its warp cost this turn." Kept only
    /// in a game with a card that reads it (`vellum_kernel`'s `TurnFlag::NonlandLeft` and
    /// `TurnFlag::SpellWarped`). Insatiable Skittermaw and Hylderblade ask it.
    ///
    /// [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c
    /// [CR 702.185c]: https://yawgatog.com/resources/magic-rules/#R702185c
    pub const VOID: Self = Self::Any(&[
        Self::Compare(
            Amount::Tally(Players::EachPlayer, Tally::NonlandsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        Self::Compare(
            Amount::Tally(Players::EachPlayer, Tally::SpellsWarped, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
    ]);

    /// You have cycled no card this turn, so the next is "the first card you cycle each turn", which
    /// Gavi, Nest Warden asks beside [`crate::CostedAbilities::FreeCycling`]. A card cycled before
    /// the permanent that asks arrived was the first all the same.
    pub const NO_CARD_CYCLED: Self = Self::Compare(
        Amount::Tally(Players::You, Tally::CardsCycled, Span::ThisTurn),
        Comparison::Equal,
        Amount::Fixed(0),
    );

    /// "If you've played a land or cast a spell this turn from anywhere other than your hand":
    /// at least one of `players` did ([CR 701.18b]): "To play a card means to play that card as a
    /// land or to cast that card as a spell, whichever is appropriate." Kept only in a game with
    /// a card that reads it (`vellum_kernel`'s `TurnFlag::PlayedFromElsewhere`). Spider-Man
    /// 2099 asks it of its controller, and counts itself when it was cast from a graveyard.
    ///
    /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
    #[allow(non_snake_case)]
    pub const fn PlayedFromElsewhere(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::PlayedFromElsewhere, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "If you played a card from exile this turn" (or negated, "if you didn't play a card from
    /// exile this turn"): at least one of `players` played a land or cast a spell from exile this
    /// turn ([CR 701.18b]): "To play a card means to play that card as a land or to cast that
    /// card as a spell, whichever is appropriate." Kept only in a game with a card that reads it
    /// (`vellum_kernel`'s `TurnFlag::PlayedFromExile`). Visions of Phyrexia asks it of its
    /// controller.
    ///
    /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
    #[allow(non_snake_case)]
    pub const fn PlayedFromExile(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::PlayedFromExile, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "You can't cast ~ during your first, second, or third turns of the game", as what
    /// [`crate::Face::cast_only_if`] takes: it isn't one of the first `turns` turns of the
    /// caster's. Another player's turn is no such turn, so a spell with flash may be cast then.
    pub const NOT_IN_YOUR_FIRST_THREE_TURNS: Self = Self::Not(&Self::All(&[
        Self::TurnOf(Players::You),
        Self::TurnsBegun(Players::You, Comparison::AtMost, 3),
    ]));

    /// "If this creature was cast this turn", asked by a static ability of the permanent. A spell
    /// never stays on the stack into another turn, so a permanent that was cast and entered this
    /// turn was cast this turn. One that left and came back is a new object, which was not cast
    /// ([CR 400.7]): "An object that moves from one zone to another becomes a new object with no
    /// memory of, or relation to, its previous existence." Rock Jockey.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    pub const WAS_CAST_THIS_TURN: Self = Self::All(&[
        Self::WasCast(Objects::This),
        Self::EnteredThisTurn(Objects::This),
    ]);

    /// At least one of `players` gained a positive amount of life this turn.
    #[allow(non_snake_case)]
    pub const fn GainedLifeThisTurn(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }

    /// "If an opponent was dealt damage this turn" (bloodthirst, see CR 702.54a): at least one
    /// of the named players was dealt more than 0 damage this turn, by any source, after
    /// prevention. Damage dealt to a planeswalker a player controls is not dealt to that
    /// player. Kept only in a game with a card that reads it (`vellum_kernel`'s
    /// `TurnFlag::DealtDamage`). Stormblood Berserker, Bloodrage Vampire and Bloodlord of
    /// Vaasgoth ask it of an opponent.
    #[allow(non_snake_case)]
    pub const fn DealtDamageThisTurn(players: Players) -> Self {
        Self::Compare(
            Amount::Tally(players, Tally::DealtDamage, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }
}
