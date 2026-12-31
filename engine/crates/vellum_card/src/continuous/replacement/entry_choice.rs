//! What a permanent does, once for each object it chooses, as it enters
//! ([`super::Rewrite::ForEach`]): devour's sacrifice, amplify's reveal,
//! Mimeoplasm's exile and Ulamog's Despoiler's processing, and the constructors of the replacements that choose as their permanent enters.

use super::{ChosenKind, Replaced, Replacement, Rewrite};
use crate::characteristics::{Colors, Keywords};
use crate::counter::CounterKind;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::index::ExceptIx;
use crate::mana::ManaColor;

/// The action a [`super::Rewrite::ForEach`] replacement has its controller take with each
/// object chosen as the permanent enters, before it enters (see CR 614.12a). The permanent
/// enters with `per` +1/+1 counters for each object chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EntryAction {
    /// Sacrifice each chosen permanent, among the other permanents its controller controls:
    /// devour ([CR 702.82a]): "“Devour N” means “As this object enters, you may sacrifice any
    /// number of creatures. This permanent enters with N +1/+1 counters on it for each
    /// creature sacrificed this way.”" Devour [quality] sacrifices the permanents its filter
    /// accepts instead ([CR 702.82c]), and the number sacrificed is what the permanent
    /// "devoured" ([CR 702.82b], [`crate::Amount::Devoured`]). Mycoloth has
    /// devour, Caprichrome has devour artifact and Feasting Hobbit has devour
    /// Food.
    ///
    /// [CR 702.82a]: https://yawgatog.com/resources/magic-rules/#R70282a
    /// [CR 702.82b]: https://yawgatog.com/resources/magic-rules/#R70282b
    /// [CR 702.82c]: https://yawgatog.com/resources/magic-rules/#R70282c
    Sacrifice,
    /// Devour X, where X is the number of creatures devoured this way: [`EntryAction::Sacrifice`],
    /// but each object sacrificed gives `per` +1/+1 counters for each one sacrificed, so three
    /// creatures give nine. The number devoured is still the number sacrificed. Thromok the
    /// Insatiable.
    SacrificeForThatMany,
    /// Sacrifice each chosen permanent, as [`EntryAction::Sacrifice`] does, and have the permanent's
    /// power become the total power of those sacrificed and its toughness their total toughness: "As
    /// this creature enters, sacrifice any number of creatures. This creature's power becomes the
    /// total power of those creatures and its toughness becomes their total toughness." Each is read
    /// as it last was on the battlefield, and a negative number lowers the total. The two numbers are
    /// copiable values ([CR 707.2]): "The copiable values are the values derived from the text
    /// printed on the object ... as modified by ... “as . . . enters” ... abilities that set power and
    /// toughness". With nothing sacrificed both are 0. A total past 127 or
    /// below -127, the range of a copiable number, is held at it. This is no devour, so the permanent devoured
    /// nothing, and `per` is 0. Dracoplasm.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    SacrificeForSize,
    /// Remove every counter from every permanent on the battlefield that the filter accepts,
    /// whoever controls it, with nothing to choose: "As this creature enters, remove all counters
    /// from all permanents." The permanent enters with `per` +1/+1 counters for each counter
    /// removed, of any kind. The counters that players have stay. Thief of Blood.
    RemoveEveryCounter,
    /// Reveal each chosen card from its controller's hand: amplify ([CR 702.38a]): "“Amplify
    /// N” means “As this object enters, reveal any number of cards from your hand that share a
    /// creature type with it. This permanent enters with N +1/+1 counters on it for each card
    /// revealed this way. You can't reveal this card or any other cards that are entering the
    /// battlefield at the same time as this card.”" Aven Warhawk, Kilnmouth Dragon and Canopy
    /// Crawler have amplify.
    ///
    /// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
    RevealFromHand,
    /// Exile the chosen cards, at most X of them, from its controller's graveyard: "As
    /// Mimeoplasm enters, exile up to X creature cards from your graveyard." X is the value
    /// chosen as the permanent's spell was cast ([CR 107.3m]), and 0 for one that wasn't cast.
    /// The cards are exiled with the permanent ([`crate::TargetSpec::exiled_with_this`]), so an ability
    /// of its own finds them ([CR 607.2b]).
    ///
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    /// [CR 607.2b]: https://yawgatog.com/resources/magic-rules/#R6072b
    ExileFromGraveyard,
    /// Exile one chosen card from any graveyard as the permanent enters, before it enters (see
    /// [CR 614.12a]). For example, Dermotaxi says "As this Vehicle enters, exile a creature card
    /// from a graveyard." The choice is mandatory if any graveyard holds a card the filter accepts.
    /// The card is exiled with the permanent ([`crate::Objects::ExiledWithThis`]), so a linked
    /// ability of its own finds it (see [CR 607.2b]). `per` is 0; no counters are added.
    ///
    /// [CR 607.2b]: https://yawgatog.com/resources/magic-rules/#R6072b
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    ExileOneFromAnyGraveyard,
    /// Exile one chosen card from its controller's graveyard, as
    /// [`EntryAction::ExileOneFromAnyGraveyard`] does from any: "As this creature enters, exile an
    /// instant or sorcery card from your graveyard" (Living Lore).
    ExileOneFromYourGraveyard,
    /// Exile any number of chosen cards, none included, from its controller's graveyard: "As
    /// this creature enters, exile any number of creature cards from your graveyard" (Sutured
    /// Ghoul). They are exiled with the permanent, as
    /// [`EntryAction::ExileOneFromAnyGraveyard`]'s card is.
    ExileAnyFromYourGraveyard,
    /// Return at most one chosen permanent its controller controls to its owner's hand: "As this
    /// creature enters, you may return a nonland permanent you control to its owner's hand. If
    /// you do, this creature enters with a +1/+1 counter on it" (Rescuer Sphinx). The choice is
    /// among the permanents already on the battlefield, made before the permanent enters (see
    /// [CR 614.12a]), and `per` counters are added if the chosen permanent left.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    ReturnToHand,
    /// Put exactly this many cards that opponents own from exile into their owners' graveyards, or
    /// none: "As this creature enters, you may put two cards your opponents own from exile into
    /// their owners' graveyards. If you do, this creature enters with four +1/+1 counters on it"
    /// (Ulamog's Despoiler). Its controller is asked only while there are as many, says yes or no,
    /// and then picks them as for [`crate::CostPart::process`]. Unlike the other actions, `per`
    /// counters are added once and not for each card. A card that a replacement keeps in exile
    /// counts as put into the graveyard.
    Process(u8),
    /// "As Sin enters, remove all counters from any number of artifacts, creatures, and
    /// enchantments" (Sin, Unending Cataclysm): remove every counter of every kind from each
    /// chosen permanent, whoever controls it. The choice is among the permanents already on the
    /// battlefield that have a counter, made before the permanent enters (see [CR 614.12a]), and is
    /// no target. Unlike the other actions, `per` counters are added for each counter removed and
    /// not for each object chosen. A counter that stays is not counted.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    RemoveAllCounters,
    /// Discard any number of matching cards and add `per` counters of each of these kinds whose
    /// keyword a discarded card has: "As Indominus Rex enters, discard any number of creature cards.
    /// It enters with a flying counter on it if a card discarded this way has flying. The same is
    /// true for first strike, ..." The kinds are the printed list, in its order, and no other
    /// ability counts. Several cards with one keyword give no more counters than one does. The cards
    /// are discarded together before the permanent enters (see [CR 614.12a]), and each is read where
    /// the discard put it. One put into a hidden zone without being revealed has no keyword to read
    /// (see [CR 701.9c]).
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    /// [CR 701.9c]: https://yawgatog.com/resources/magic-rules/#R7019c
    DiscardForCounters(&'static [CounterKind]),
}

impl Replacement {
    /// Whether its permanent's controller is asked something as the permanent enters
    /// ([`Rewrite::asks_as_enters`]): not by what happens as it transforms.
    pub const fn asks_as_enters(&self) -> bool {
        !matches!(
            self.replaces,
            Replaced::ThisTransforms | Replaced::ThisAttaches(_)
        ) && self.rewrite.asks_as_enters()
    }

    /// "As this becomes attached to a [permanent `to` accepts], choose a [kind]"
    /// ([`Replaced::ThisAttaches`]): a card name among those of cards `among` accepts, or any
    /// creature type. The permanent remembers the last value of each kind it chose, in place of
    /// the one before, also while it is attached to nothing. Its static ability reads them with
    /// [`crate::Modification::Chosen`]. A permanent that chooses two values has two of these
    /// abilities, one after the other. Psychic Paper.
    pub const fn choose_value_as_attached(
        to: &'static Filter,
        kind: ChosenKind,
        among: Option<&'static Filter>,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::ThisAttaches(to),
            rewrite: Rewrite::Choose(kind, among),
        }
    }

    /// "As this enters, choose a nonland card name": a card name, offered only among the names
    /// of cards `among` accepts, as Meddling Mage and Nevermore say. The permanent remembers
    /// the name for as long as it stays ([`Replacement::choose_as_enters`]).
    pub const fn choose_name_as_enters_among(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::Choose(ChosenKind::CardName, Some(among)))
    }

    /// "As this enters, choose [count] abilities from among [keywords]"
    /// ([`Rewrite::ChooseKeywords`]). A static ability gives the chosen ones with
    /// [`crate::Modification::Chosen`] of [`ChosenKind::Keywords`].
    pub const fn choose_keywords_as_enters(
        among: &'static [crate::Keywords],
        count: u8,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::ChooseKeywords { among, count })
    }

    /// "As this enters, choose a card type other than creature": a card type, offered only
    /// among those `among` accepts, a filter of card types and nothing else. The permanent
    /// remembers the type for as long as it stays ([`Replacement::choose_as_enters`]).
    pub const fn choose_card_type_as_enters_among(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::Choose(ChosenKind::CardType, Some(among)))
    }

    /// "As this enters, choose a card type shared among `cards` exiled cards used to craft it"
    /// ([CR 702.167c]): a type that at least that many of the materials have, as they are in exile.
    /// So a land that was a creature as it was exiled is a land alone. Where there is no such type,
    /// as when the materials were tokens, nothing is chosen. The permanent remembers the type for as
    /// long as it stays ([`Replacement::choose_as_enters`]). Apex Observatory.
    ///
    /// [CR 702.167c]: https://yawgatog.com/resources/magic-rules/#R702167c
    pub const fn choose_shared_card_type_as_enters(cards: u8) -> Replacement {
        Replacement::this_enters(Rewrite::ChooseSharedCardType(cards))
    }

    /// "As this becomes attached to a [permanent `to` accepts], choose [one of `cards`]"
    /// ([`Replaced::ThisAttaches`], [`Rewrite::ChooseCard`]). Its controller is asked each
    /// time it becomes attached, and may choose the same card again. Dinosaur Headdress.
    pub const fn choose_as_attached(to: &'static Filter, cards: Objects) -> Replacement {
        Replacement {
            replaces: Replaced::ThisAttaches(to),
            rewrite: Rewrite::ChooseCard(cards),
        }
    }

    /// "As this enters, choose a color other than red" (Thriving Bluff): a color other than the
    /// printed one, whatever mana is available. The permanent remembers it as one chosen among
    /// all five ([`Replacement::choose_as_enters`]), with the same question
    /// ([CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)): "If a replacement
    /// effect that modifies how a permanent enters the battlefield requires a choice, that
    /// choice is made before the permanent enters the battlefield."
    pub const fn choose_color_as_enters_other_than(color: ManaColor) -> Replacement {
        const WHITE: Filter = Filter::Not(&Filter::Colors(Colors::WHITE));
        const BLUE: Filter = Filter::Not(&Filter::Colors(Colors::BLUE));
        const BLACK: Filter = Filter::Not(&Filter::Colors(Colors::BLACK));
        const RED: Filter = Filter::Not(&Filter::Colors(Colors::RED));
        const GREEN: Filter = Filter::Not(&Filter::Colors(Colors::GREEN));
        let among: &'static Filter = match color {
            ManaColor::White => &WHITE,
            ManaColor::Blue => &BLUE,
            ManaColor::Black => &BLACK,
            ManaColor::Red => &RED,
            ManaColor::Green => &GREEN,
            ManaColor::Colorless => panic!("colorless is not a color"),
        };
        Replacement::this_enters(Rewrite::Choose(ChosenKind::Color, Some(among)))
    }

    /// "As this enters, choose Elemental, Elf, or Goblin": a creature type, offered only among the
    /// words `types` lists, a [`Filter::AnyOf`] of [`Filter::Subtype`]s in the printed order. Each
    /// is offered whether or not a card of the game has it, and no other type is. The permanent
    /// remembers the type for as long as it stays ([`Replacement::choose_as_enters`]).
    /// Eclipsed Realms.
    pub const fn creature_type_from(types: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::Choose(ChosenKind::CreatureType, Some(types)))
    }

    /// "As this enters, choose black or red" or "choose Island or Swamp": a value of `kind`, offered
    /// only among those `among` lists. The kind is a color, with [`Filter::Colors`] of the colors
    /// named, or a basic land type, with a [`Filter::AnyOf`] of [`Filter::Subtype`]s in the printed
    /// order. The permanent remembers the value as one chosen among them all
    /// ([`Replacement::choose_as_enters`]). Mangara's Equity, Roots of Life.
    pub const fn choose_as_enters_among(kind: ChosenKind, among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::Choose(kind, Some(among)))
    }

    /// "As this enters, you and an opponent each choose a card name", among the names of cards
    /// `among` accepts ([`Rewrite::ChooseNamesWithOpponent`]). Null Chamber.
    pub const fn choose_names_with_opponent_as_enters(among: Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ChooseNamesWithOpponent { among })
    }

    /// "As this enters, secretly choose an opponent" ([`Rewrite::ChooseOpponentSecretly`]). The
    /// choice is made before the permanent enters ([CR 614.12a]), and the permanent remembers it as
    /// [`crate::ChoiceEffect::RememberOpponentSecretly`] would: the other players see that a choice
    /// was made and not which, and only the player who made it can pay
    /// [`crate::CostPart::REVEAL_CHOSEN_OPPONENT`]. A permanent that becomes a copy of one after it
    /// entered has no choice. Emissary of Grudges.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    pub const CHOOSE_OPPONENT_SECRETLY: Replacement =
        Replacement::this_enters(Rewrite::ChooseOpponentSecretly);

    /// "As this enters, an opponent chooses a [kind]" ([`Rewrite::ChooseByOpponent`]). The
    /// permanent remembers the value as one its controller chose would be
    /// ([`Replacement::choose_as_enters`]). Callous Oppressor.
    pub const fn choose_by_opponent_as_enters(kind: ChosenKind) -> Replacement {
        Replacement::this_enters(Rewrite::ChooseByOpponent(kind))
    }

    /// "As this enters, choose a number" ([`ChosenKind::A_NUMBER`]). The permanent remembers the
    /// number for as long as it stays, and [`Filter::ChosenNumberIs`] reads it.
    pub const fn choose_number_as_enters() -> Replacement {
        Replacement::this_enters(Rewrite::Choose(ChosenKind::A_NUMBER, None))
    }

    /// "As this enters, pay any amount of life" ([`Rewrite::PayLifeAsEnters`]), from 0 to its
    /// controller's life total ([CR 119.4]). Its later abilities read the life paid as
    /// [`crate::PaidAmount::EntryLifePaid`]. Phyrexian Processor.
    ///
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    pub const fn pay_life_as_enters() -> Replacement {
        Replacement::this_enters(Rewrite::PayLifeAsEnters)
    }

    /// "As this creature enters, pay any amount of life. The amount you pay can't be more than
    /// [`most`]" ([`Rewrite::PayLifeAsEntersUpTo`]): from 0 to the lesser of `most`, counted before
    /// the permanent enters ([CR 614.12a]), and its controller's life total. Its later abilities read
    /// the life paid as [`crate::PaidAmount::EntryLifePaid`]. Nameless Race.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    pub const fn pay_life_as_enters_up_to(most: &'static crate::Amount) -> Replacement {
        Replacement::this_enters(Rewrite::PayLifeAsEntersUpTo(most))
    }

    /// "As this enters, choose [min], ..., or [max] at random" ([`Rewrite::ChooseRandomNumber`]).
    pub const fn choose_random_number_as_enters(min: u32, max: u32) -> Replacement {
        Replacement::this_enters(Rewrite::ChooseRandomNumber { min, max })
    }

    /// "As this enters, choose another [permanent `among` accepts]"
    /// ([`Rewrite::ChoosePermanent`]). The permanent that enters is never offered.
    pub const fn choose_permanent_as_enters(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ChoosePermanent {
            among,
            optional: false,
        })
    }

    /// "As this enters, choose a [permanent `among` accepts] you control it could be attached to.
    /// If you do, it enters attached to that permanent" ([`Rewrite::EntersAttachedToChosen`], see
    /// [CR 614.1c]). The filter need not say "you control". The choice is made before it enters, so
    /// nobody can respond to it, and is not optional. It is no target, so hexproof and shroud do not
    /// matter, but protection from the attachment rules a permanent out. With none to choose, it
    /// enters attached to nothing. Grifter's Blade.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    pub const fn enters_attached_to_chosen(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::EntersAttachedToChosen(among))
    }

    /// "As this enters, you may exchange its text box and another [permanent `among` accepts]'s"
    /// ([CR 612.5], [`Rewrite::ExchangeRulesTextWithChosen`]): "This replaces all of the rules text of
    /// each object with the rules text of the other object." The permanent is chosen before entry
    /// among those already there, with no target (see CR 614.12a), and the text boxes are exchanged
    /// as this has entered, before anything triggers. Each half lasts as long as its permanent
    /// stays. Deadpool, Trading Card.
    ///
    /// [CR 612.5]: https://yawgatog.com/resources/magic-rules/#R6125
    pub const fn exchange_rules_text_as_enters(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ExchangeRulesTextWithChosen(among))
    }

    /// "As this enters, put a [kind] counter on a [permanent `among` accepts] you control"
    /// ([`Rewrite::PutCounterOnControlled`]). The filter need not say "you control".
    pub const fn put_counter_as_enters(among: &'static Filter, kind: CounterKind) -> Replacement {
        Replacement::this_enters(Rewrite::PutCounterOnControlled { among, kind })
    }

    /// "This enters under the control of an opponent of your choice"
    /// ([`Rewrite::EntersUnderChosenOpponent`], see [CR 614.12a]). The player it would otherwise
    /// enter under chooses, before anything reads who will control it (see [CR 616.1b]). With no
    /// opponent left it enters under that player. Captive Audience.
    ///
    /// [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
    /// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
    pub const ENTERS_UNDER_CHOSEN_OPPONENT: Replacement =
        Replacement::this_enters(Rewrite::EntersUnderChosenOpponent);

    /// "As this enters, each opponent reveals their hand. You choose the name of a [card `among`
    /// accepts] revealed this way." ([`Rewrite::NameFromHands`]).
    /// [`crate::Governed::CastNamed`] reads the name. Alhammarret, High Arbiter.
    pub const fn name_from_hands_as_enters(among: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::NameFromHands(Players::EachOpponent, among))
    }

    /// "As this enters, look at an opponent's hand" ([`Rewrite::LookAtHand`]).
    pub const LOOK_AT_OPPONENTS_HAND: Replacement =
        Replacement::this_enters(Rewrite::LookAtHand(Players::EachOpponent));

    /// "As this enters, you may reveal a [card `filter` accepts] from your hand. This enters
    /// tapped unless you revealed a [card] this way or you control a [permanent `filter`
    /// accepts]" (Fortified Beachhead). One who controls such a permanent is not asked.
    pub const fn enters_tapped_unless_reveal_or_control(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::EntersTappedUnlessRevealOrControl(filter))
    }

    /// "As this enters, you may reveal a [card `filter` accepts] from your hand. If you do or if
    /// you control a [permanent `filter` accepts], this enters with [`count`] [`kind`] counters
    /// on it" (Dragon's Disciple). One who controls such a permanent is not asked, since
    /// revealing a card too adds nothing.
    ///
    /// [`count`]: Rewrite::RevealOrControlCounter::count
    /// [`kind`]: Rewrite::RevealOrControlCounter::kind
    pub const fn counter_if_reveal_or_control(
        filter: &'static Filter,
        kind: CounterKind,
        count: u8,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::RevealOrControlCounter {
            filter,
            kind,
            count,
        })
    }

    /// "As this enters, you may reveal a [card `filter` accepts] from your hand. If you don't,
    /// this enters tapped." (the Snarl lands). Its controller is asked only while they hold
    /// such a card.
    pub const fn enters_tapped_unless_reveal(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::EntersTappedUnlessReveal(filter))
    }

    /// "As long as this card is in your graveyard, if you would learn, you may instead return
    /// this card to the battlefield." The ability that says it works in a graveyard.
    pub const LEARN_RETURNS_THIS: Replacement = Replacement {
        replaces: super::Replaced::Learn,
        rewrite: Rewrite::ReturnToBattlefield,
    };

    /// "As this enters, you may return a [permanent `filter` accepts] you control to its owner's
    /// hand. If you do, this enters with `per` +1/+1 counters on it"
    /// ([`EntryAction::ReturnToHand`]). The filter need not say "you control".
    pub const fn return_as_enters(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::ReturnToHand,
            per,
            filter,
        })
    }

    /// "As this enters, you may put `n` cards your opponents own from exile into their owners'
    /// graveyards. If you do, this enters with `counters` +1/+1 counters on it"
    /// ([`EntryAction::Process`]). Ulamog's Despoiler.
    pub const fn process_as_enters(n: u8, counters: u8) -> Replacement {
        assert!(n > 0, "processing takes at least one card");
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::Process(n),
            per: counters,
            filter: &Filter::Any,
        })
    }

    /// "As this enters, remove all counters from any number of [permanents `filter` accepts]. This
    /// enters with X +1/+1 counters on it, where X is `per` times the number of counters removed
    /// this way" ([`EntryAction::RemoveAllCounters`]). The permanents may be anyone's.
    pub const fn remove_counters_as_enters(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::RemoveAllCounters,
            per,
            filter,
        })
    }

    /// "As this enters, discard any number of [cards `filter` accepts]. It enters with a [kind]
    /// counter on it if a card discarded this way has [the keyword of the kind]. The same is true
    /// for [the other `kinds`]" ([`EntryAction::DiscardForCounters`]). Indominus Rex, Alpha.
    pub const fn discard_as_enters_for_keyword_counters(
        filter: &'static Filter,
        kinds: &'static [CounterKind],
    ) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::DiscardForCounters(kinds),
            per: 1,
            filter,
        })
    }

    /// Devour N [quality] ([`EntryAction::Sacrifice`]): "As this enters, you may sacrifice any
    /// number of [permanents `filter` accepts]. It enters with N +1/+1 counters on it for each
    /// one sacrificed this way." A card with devour [quality] keeps it in a static and hands it
    /// to [`crate::Ability::devour_filtered`]; plain devour is [`crate::Ability::devour`].
    pub const fn devour(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::Sacrifice,
            per,
            filter,
        })
    }

    /// Devour X, where X is the number of [permanents `filter` accepts] devoured this way
    /// ([`EntryAction::SacrificeForThatMany`]), for [`crate::Ability::replacing`].
    pub const fn devour_that_many(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::SacrificeForThatMany,
            per: 1,
            filter,
        })
    }

    /// "As this enters, sacrifice any number of [permanents `filter` accepts]. Its power becomes the
    /// total power of those permanents and its toughness becomes their total toughness"
    /// ([`EntryAction::SacrificeForSize`]). Dracoplasm.
    pub const fn sacrifice_for_size_as_enters(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::SacrificeForSize,
            per: 0,
            filter,
        })
    }

    /// "As this enters, remove all counters from all [permanents `filter` accepts]. This enters
    /// with `per` +1/+1 counters on it for each counter removed this way"
    /// ([`EntryAction::RemoveEveryCounter`]).
    pub const fn remove_every_counter_as_enters(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::RemoveEveryCounter,
            per,
            filter,
        })
    }

    /// Amplify N ([`EntryAction::RevealFromHand`]): "As this enters, reveal any number of cards
    /// from your hand that share a creature type with it. It enters with N +1/+1 counters on
    /// it for each card revealed this way."
    pub const fn amplify(per: u8) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::RevealFromHand,
            per,
            filter: &Filter::SharesCreatureTypeWithThis,
        })
    }

    /// "As this enters, you may reveal any number of [other cards `filter` accepts] from your hand.
    /// It enters with `per` +1/+1 counters on it for each card revealed this way."
    /// ([`EntryAction::RevealFromHand`]). Amplify is the same for cards that share a creature type
    /// with it ([`Replacement::amplify`]). Arsenal Thresher.
    pub const fn reveal_as_enters(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::RevealFromHand,
            per,
            filter,
        })
    }

    /// "As this enters, exile up to X [cards `filter` accepts] from your graveyard. It enters with
    /// `per` +1/+1 counters on it for each card exiled this way."
    /// ([`EntryAction::ExileFromGraveyard`]).
    pub const fn exile_up_to_x_as_enters(per: u8, filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::ExileFromGraveyard,
            per,
            filter,
        })
    }

    /// "As this enters, exile any number of [cards `filter` accepts] from your graveyard."
    /// ([`EntryAction::ExileAnyFromYourGraveyard`]).
    pub const fn exile_any_from_your_graveyard_as_enters(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::ExileAnyFromYourGraveyard,
            per: 0,
            filter,
        })
    }

    /// "As this enters, exile a [card `filter` accepts] from a graveyard."
    /// ([`EntryAction::ExileOneFromAnyGraveyard`]). Mandatory if any graveyard holds one.
    pub const fn exile_from_graveyard_as_enters(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::ExileOneFromAnyGraveyard,
            per: 0,
            filter,
        })
    }

    /// "As this enters, exile a [card `filter` accepts] from your graveyard."
    /// ([`EntryAction::ExileOneFromYourGraveyard`]). Mandatory if your graveyard holds one.
    pub const fn exile_from_your_graveyard_as_enters(filter: &'static Filter) -> Replacement {
        Replacement::this_enters(Rewrite::ForEach {
            action: EntryAction::ExileOneFromYourGraveyard,
            per: 0,
            filter,
        })
    }

    /// Whether it puts cards from exile into their owners' graveyards ([`EntryAction::Process`]).
    pub const fn processes(&self) -> bool {
        matches!(
            self.rewrite,
            Rewrite::ForEach {
                action: EntryAction::Process(_),
                ..
            }
        )
    }

    /// Tribute N ([CR 702.104a]): "“Tribute N” means “As this creature enters, choose an
    /// opponent. That player may put an additional N +1/+1 counters on it as it enters.”"
    /// Whether it was paid is [`crate::Condition::TributeNotPaid`] ([CR 702.104b]). Thunder
    /// Brute, Nessian Demolok and Oracle of Bones have it.
    ///
    /// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
    /// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
    pub const fn tribute(n: u8) -> Replacement {
        Replacement::this_enters(Rewrite::Tribute(n))
    }

    /// Riot ([`Rewrite::MayAddCounter`]): "You may have this permanent enter with an
    /// additional +1/+1 counter on it. If you don't, it gains haste."
    pub const fn riot() -> Replacement {
        Replacement::this_enters(Rewrite::MayAddCounter {
            kind: CounterKind::PlusOne,
            otherwise: Keywords::HASTE,
        })
    }

    /// Unleash's first ability ([`Rewrite::MayAddCounter`]): "You may have this permanent
    /// enter with an additional +1/+1 counter on it."
    pub const fn unleash() -> Replacement {
        Replacement::this_enters(Rewrite::MayAddCounter {
            kind: CounterKind::PlusOne,
            otherwise: Keywords::NONE,
        })
    }
}

impl Rewrite {
    /// The forms the permanent may become as it enters, if it does: one its controller chooses
    /// ([`Rewrite::EntersAsForm`]), or one that a coin decides ([`Rewrite::EntersAsFlippedForm`]).
    pub const fn forms(&self) -> Option<&'static [ExceptIx]> {
        if let Rewrite::EntersAsForm(forms) = *self {
            Some(forms)
        } else if let Rewrite::EntersAsFlippedForm(forms) = *self {
            Some(forms)
        } else {
            None
        }
    }

    /// Whether this rewrite of a permanent's own entering asks its controller a question as
    /// the permanent enters: a value to choose, a permanent to copy, a form, whether to pay a cost, or
    /// which permanents to devour or cards to reveal, whether to pay tribute, whose hand to
    /// look at, which revealed card to name, or which opponent controls it. Every place that decides whether an entering permanent may
    /// ask reads this one list, so a new entering choice cannot be missed by one of them. A form that
    /// a coin decides asks nobody and is listed too, because it is settled where the choice of a form
    /// is, and each of several tokens flips a coin of its own. So is a size that dice decide.
    pub const fn asks_as_enters(&self) -> bool {
        matches!(
            self,
            Rewrite::Choose(..)
                | Rewrite::ChooseSharedCardType(_)
                | Rewrite::ChooseKeywords { .. }
                | Rewrite::ChooseByOpponent(_)
                | Rewrite::ChooseOpponentSecretly
                | Rewrite::ChooseNamesWithOpponent { .. }
                | Rewrite::EntersAttachedToChosen(_)
                | Rewrite::ChoosePermanent { .. }
                | Rewrite::ExchangeRulesTextWithChosen(_)
                | Rewrite::PutCounterOnControlled { .. }
                | Rewrite::EntersAsFlippedForm(_)
                | Rewrite::EntersAsForm(_)
                | Rewrite::EnterAsCopy { .. }
                | Rewrite::EnterAsCopyWithCounter { .. }
                | Rewrite::EnterAsCopyGaining { .. }
                | Rewrite::EnterAsCopyThenGain { .. }
                | Rewrite::EnterAsCopyWithCounters { .. }
                | Rewrite::CopyOneExilePair { .. }
                | Rewrite::EnterAsCopyWithCopiedCounters { .. }
                | Rewrite::EntersUnless { .. }
                | Rewrite::RevealOrControlCounter { .. }
                | Rewrite::EntersTappedUnlessRevealOrControl(_)
                | Rewrite::EntersTappedUnlessReveal(_)
                | Rewrite::EntersTappedUnlessPayLife(_)
                | Rewrite::PayLifeAsEnters
                | Rewrite::PayLifeAsEntersUpTo(_)
                | Rewrite::EnterTappedForCounters(..)
                | Rewrite::ForEach { .. }
                | Rewrite::EnterWithRolledBasePt { .. }
                | Rewrite::MayAddCounter { .. }
                | Rewrite::Tribute(_)
                | Rewrite::EntersUnderChosenOpponent
                | Rewrite::LookAtHand(_)
                | Rewrite::NameFromHands(..)
                | Rewrite::EntersWithChoiceOfCounters(_)
                | Rewrite::EntersWithChosenCounters { .. }
                | Rewrite::EntersWithCounterChoice { .. }
        )
    }
}
