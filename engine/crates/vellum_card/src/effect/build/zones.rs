//! Builders for instructions that move objects between zones, or search, draw, discard,
//! mill and otherwise look through a library.

use crate::ChooseTotal;
use crate::characteristics::Types;
use crate::continuous::{Duration, Replacement};
use crate::effect::{
    Amount, Bring, Choose, Departure, Effect, Found, INTO_HAND, LibraryOrder, LibraryPosition,
    LibraryRest, Objects, Players, PutOnto, Regeneration, Taken,
};
use crate::filter::Filter;
use crate::ids::Zone;

/// [`Effect::ReplaceUntil`], "if a card would be put into your graveyard from anywhere this turn,
/// exile it instead", or "until end of turn, if you would put one or more +1/+1 counters on a
/// creature you control, put that many plus one +1/+1 counters on it instead"
/// ([`Replacement::counters_you_put_on`]), or "until end of turn, if one or more tokens would be
/// created under your control, twice that many of those tokens are created instead", or "the next
/// time one or more enchantment creatures you control enter this turn, each enters with two
/// additional +1/+1 counters on it" ([`Replacement::next_enter_with_counters`]), or "they enter as
/// copies of the chosen creature" ([`Replacement::next_enter_as_copies_of`]), or "until your
/// next turn, ... each creature you control enters with an additional +1/+1 counter on it"
/// ([`Replacement::others_enter_with_counters`], which excludes nothing here, since no permanent
/// says it): a replacement effect of the resolving spell or ability's controller
/// ([CR 614.1a]): "Effects that use the word 'instead' are replacement effects." It is a
/// continuous effect that lasts for `duration` (see [CR 611.2]), whoever controls the permanent
/// whose ability made it from then on. An ability that resolves twice starts two effects, and each
/// applies once to an event ([CR 614.5]): "it gets only one opportunity to affect an event".
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
/// [CR 611.2]: https://yawgatog.com/resources/magic-rules/#R6112
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
pub const fn replace_until(replacement: &'static Replacement, duration: Duration) -> Effect {
    Effect::ReplaceUntil {
        replacement,
        duration,
    }
}

/// [`Effect::ReplaceNextDraw`]: "the next time [player] would draw a card this turn, instead
/// [effect]". Within `instead`, [`super::that_player`] is the player whose draw it replaces
/// ([CR 614.6]): "If an event is replaced, it never happens." It ends with the turn, and the
/// first draw it replaces uses it up, so in "draw two cards" the first is replaced and the second
/// drawn ([CR 121.2]), and two such effects replace two draws. A draw from an empty library is
/// replaced too (see CR 614.11), and then nobody loses for it. Urabrask, Heretic Praetor.
///
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
/// [CR 121.2]: https://yawgatog.com/resources/magic-rules/#R1212
pub const fn replace_next_draw(player: Players, instead: &'static Effect) -> Effect {
    Effect::ReplaceNextDraw { player, instead }
}

/// [`Effect::Counter`]: "counter [spell]".
pub const fn counter(objects: Objects) -> Effect {
    Effect::Counter(objects)
}

/// [`StackEffect::CounterThenMayCopy`](crate::StackEffect::CounterThenMayCopy): "counter
/// [spell]. If [condition], you may copy the spell countered this way. You may choose new
/// targets for the copy."
pub const fn counter_then_may_copy(spell: Objects, condition: &'static crate::Condition) -> Effect {
    Effect::OnStack(crate::StackEffect::CounterThenMayCopy { spell, condition })
}

/// [`Effect::CounterInto`] exile: "counter [spell]. If that spell is countered this way, exile
/// it instead of putting it into its owner's graveyard."
pub const fn counter_and_exile(spells: Objects) -> Effect {
    Effect::CounterInto {
        spells,
        zone: Zone::Exile,
    }
}

/// [`Effect::CounterInto`] the top of its owner's library: "counter [spell]. If that spell is
/// countered this way, put it on top of its owner's library instead of into that player's
/// graveyard."
pub const fn counter_to_top_of_library(spells: Objects) -> Effect {
    Effect::CounterInto {
        spells,
        zone: Zone::Library,
    }
}

/// [`Effect::ExiledInstead`] with [`Departure::Dying`]: "If [objects] would die this turn, exile
/// [them] instead", as Lava Coil and Scorching Dragonfire say of the creature they damaged. It
/// replaces only a move to the graveyard and ends with the turn ([CR 700.4]): "The term dies
/// means 'is put into a graveyard from the battlefield.'" It does so even when the instruction
/// before it dealt no damage.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
pub const fn exile_instead_if_dies_this_turn(objects: Objects) -> Effect {
    Effect::ExiledInstead {
        objects,
        of: Departure::Dying,
    }
}

/// [`Effect::ExiledInstead`] with [`Departure::Leaving`]: "If [objects] would leave the
/// battlefield, exile [them] instead of putting [them] anywhere else", as unearth and Whip of
/// Erebos say of the permanent they return. It replaces every move off the battlefield. A
/// permanent that changes zones becomes a new object without it.
pub const fn exile_instead_if_it_leaves(objects: Objects) -> Effect {
    Effect::ExiledInstead {
        objects,
        of: Departure::Leaving,
    }
}

/// [`Effect::Destroy`]: "destroy [permanents]".
pub const fn destroy(objects: Objects) -> Effect {
    Effect::Destroy {
        objects,
        regeneration: Regeneration::Allowed,
    }
}

/// [`Effect::Destroy`] with [`Regeneration::Forbidden`]: "destroy [permanents]. They can't be
/// regenerated."
pub const fn destroy_without_regeneration(objects: Objects) -> Effect {
    Effect::Destroy {
        objects,
        regeneration: Regeneration::Forbidden,
    }
}

/// [`Effect::Exile`]: "exile [objects]"
/// ([CR 701.13a](https://yawgatog.com/resources/magic-rules/#R70113a)): "To exile an object, move
/// it to the exile zone from wherever it is."
pub const fn exile(objects: Objects) -> Effect {
    Effect::Exile(objects)
}

/// [`Effect::Airbend`]: "airbend [objects]".
pub const fn airbend(objects: Objects) -> Effect {
    Effect::Airbend(objects)
}

/// [`Effect::ExileUntilThisLeaves`]: "exile [objects] until this leaves the battlefield"
/// ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): "Some one-shot effects cause an
/// object to change zones 'until' a specified event occurs. A second one-shot effect is created
/// immediately after the specified event. This second one-shot effect returns the object to its
/// previous zone."
pub const fn exile_until_this_leaves(objects: Objects) -> Effect {
    Effect::ExileUntilThisLeaves(objects)
}

/// [`Bring::ExileUntilLeaves`]: "exile [objects] until [anchor] leaves the battlefield", as
/// [`exile_until_this_leaves`] says of the ability's source. The cards are still exiled with the
/// source and not with the anchor ([CR 607.2a]). Nothing is exiled if the anchor is an illegal
/// target or has left ([CR 610.3a]): "the object doesn't move."
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
/// [CR 610.3a]: https://yawgatog.com/resources/magic-rules/#R6103a
pub const fn exile_until_leaves(objects: Objects, anchor: Objects) -> Effect {
    Effect::Bring(Bring::ExileUntilLeaves { objects, anchor })
}

/// [`Effect::ExileLinked`]: "exile [cards]", to be found among "the cards exiled with this"
/// ([`Objects::ExiledWithThis`]). The object has another ability that refers to them, and the two
/// are linked ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction to
/// exile them in the first ability."
pub const fn exile_linked(cards: Objects) -> Effect {
    Effect::ExileLinked(cards)
}

/// [`Effect::Sacrifice`]: "sacrifice [permanents]". Each one's controller does
/// ([CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)): "To sacrifice a permanent,
/// its controller moves it from the battlefield directly to its owner's graveyard."
///
/// "Sacrifice it" and "you may sacrifice it" are said to you, so [`Objects::TriggeredOn`],
/// [`Objects::AttachedTo`], [`Objects::ChosenPermanent`] and [`Objects::Granter`] name the permanent
/// only while you control it. For "its controller sacrifices it", whoever that is by then, wrap the
/// reference: `Objects::Matching(&Objects::TriggeredOn, Filter::Any)`.
pub const fn sacrifice(objects: Objects) -> Effect {
    Effect::Sacrifice(objects)
}

/// [`Effect::SacrificeChosen`]: "[player] sacrifices [count] [permanents the filter accepts] of
/// their choice". Each chooses that many they control that the filter accepts, or all when they
/// control no more, in turn order, and then all are sacrificed at once (CR 101.4, CR 701.21a).
/// Barter in Blood's "Each player sacrifices two creatures of their choice", and annihilator's.
pub const fn sacrifice_chosen(player: Players, filter: Filter, count: u8) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Fixed(count),
        distinct_types: Types::NONE,
        other: false,
    }
}

/// [`Effect::SacrificeChosen`] of "another [permanent the filter accepts]": never the
/// ability's own source, as Gut, True Soul Zealot's "sacrifice another creature or an artifact".
/// For a filter that is `Filter::AnyOf`, "another" modifies the first alternative only, so the
/// source can still be chosen as one of the others.
pub const fn sacrifice_another(player: Players, filter: Filter) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Fixed(1),
        distinct_types: Types::NONE,
        other: true,
    }
}

/// [`Effect::SacrificeChosen`] of a share: "[player] sacrifices half the [permanents the filter
/// accepts] they control of their choice, rounded down". `theirs` counts the filter's permanents
/// that each of them controls, `Amount::Count(&permanents_controlled_by(&Players::ThatPlayer,
/// filter))`, which a const fn cannot build from the filter.
pub const fn sacrifice_half(
    player: Players,
    filter: Filter,
    theirs: &'static Amount,
    round_up: bool,
) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter,
        count: Amount::Half {
            of: theirs,
            round_up,
        },
        distinct_types: Types::NONE,
        other: false,
    }
}

/// Sacrifice one permanent of each listed type, assigning a different permanent to each type.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a u16 has at most sixteen set bits"
)]
pub const fn sacrifice_one_of_each_type(player: Players, types: Types) -> Effect {
    Effect::SacrificeChosen {
        player,
        filter: Filter::Any,
        count: Amount::Fixed(types.0.count_ones() as u8),
        distinct_types: types,
        other: false,
    }
}

/// [`Effect::KeepByTypeSacrificeRest`]: each player keeps one permanent per category from
/// among those accepted by the filter, then sacrifices the rest of the filtered permanents.
pub const fn keep_by_type_sacrifice_rest(
    players: Players,
    among: Filter,
    types: &'static [Types],
) -> Effect {
    Effect::KeepByTypeSacrificeRest {
        players,
        among,
        types,
        chosen_by_you: false,
    }
}

/// [`keep_by_type_sacrifice_rest`], but "you choose the permanents for each player instead":
/// the controller of the effect makes every player's choices, in turn order from the active
/// player. Each player still sacrifices their own permanents. Mythos of Snapdax.
pub const fn keep_by_type_chosen_by_you_sacrifice_rest(
    players: Players,
    among: Filter,
    types: &'static [Types],
) -> Effect {
    Effect::KeepByTypeSacrificeRest {
        players,
        among,
        types,
        chosen_by_you: true,
    }
}

/// [`Effect::ReturnToHand`]: "return [objects] to their owners' hands".
pub const fn return_to_hand(objects: Objects) -> Effect {
    Effect::ReturnToHand(objects)
}

/// [`Effect::PutIntoGraveyard`]: "put [objects] into their owners' graveyards".
pub const fn put_into_graveyard(objects: Objects) -> Effect {
    Effect::PutIntoGraveyard(objects)
}

/// [`Effect::ReturnToBattlefield`]: "return [cards] to the battlefield under their owners'
/// control", from whatever zone each is in
/// ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect instructs a
/// player to put an object onto the battlefield, that object enters the battlefield under that
/// player's control unless the effect states otherwise." Each enters untapped as a new object
/// (CR 400.7).
pub const fn return_to_battlefield(cards: Objects) -> Effect {
    Effect::ReturnToBattlefield(cards)
}

/// [`Effect::PutOntoBattlefield`]: "return [objects] to the battlefield under [player]'s
/// control", tapped or not, remembered by the ability's source or not, as [`PutOnto`] says. An
/// instant or sorcery card stays where it is
/// ([CR 400.4a](https://yawgatog.com/resources/magic-rules/#R4004a)): "If an instant or sorcery
/// card would enter the battlefield, it remains in its previous zone."
pub const fn put_onto_battlefield(onto: &'static PutOnto) -> Effect {
    Effect::PutOntoBattlefield(onto)
}

/// [`Effect::PutOntoAttached`]: "return target Aura or Equipment card from your graveyard to the
/// battlefield attached to a creature you control" (One Last Job). `put` names the one card, or
/// with [`Objects::Those`] the cards the instruction before chose, as in "return any number of Aura
/// cards from your graveyard to the battlefield attached to creatures you control". `host` is what
/// the player who puts it there chooses among as the effect is applied: a choice and no target.
/// Each of several cards gets a host of its own choosing, the same one or another, and then all
/// enter at once. Only a permanent the card can legally be attached to may be chosen, and the player
/// may not decline. With none, an Aura stays where it is ([CR 303.4i]): "If an effect attempts to
/// put an Aura onto the battlefield attached to either an object or player it can't legally
/// enchant or an object or player that is undefined, the Aura remains in its current zone". An
/// Equipment enters all the same ([CR 301.5e]): "If an effect attempts to put an Equipment that
/// isn’t also an Aura (see rule 303.4i) onto the battlefield attached to either an object it can’t
/// legally equip or an object that is undefined, the Equipment enters the battlefield
/// unattached."
///
/// [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
/// [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
pub const fn put_onto_attached(put: &'static PutOnto, host: &'static Filter) -> Effect {
    Effect::PutOntoAttached { put, host }
}

/// "Return [objects] to the battlefield under [player]'s control": a [`PutOnto`] for
/// [`put_onto_battlefield`], untapped and not linked.
pub const fn onto_battlefield_under(objects: Objects, player: Players) -> PutOnto {
    PutOnto {
        objects,
        under: Some(player),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }
}

/// "Put [objects] onto the battlefield", each under its owner's control, untapped and not
/// linked: the [`PutOnto`] for [`put_onto_battlefield`] that names no new controller.
pub const fn onto_battlefield(objects: Objects) -> PutOnto {
    PutOnto {
        objects,
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }
}

/// [`Effect::PutIntoLibrary`]: "put [objects] into their owners' libraries [position]".
pub const fn put_into_library(objects: Objects, position: LibraryPosition) -> Effect {
    Effect::PutIntoLibrary { objects, position }
}

/// [`Effect::PutBack`]: "[player] puts [count] cards from their hand on top of their library
/// in any order".
pub const fn put_back(player: Players, count: u8) -> Effect {
    Effect::PutBack {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::PutAnyOnBottom`]: "[player] puts any number of cards from their hand on the
/// bottom of their library."
pub const fn put_any_on_bottom(player: Players) -> Effect {
    Effect::PutAnyOnBottom { player }
}

/// [`Effect::Shuffle`]: "[player] shuffles their library".
pub const fn shuffle(player: Players) -> Effect {
    Effect::Shuffle { player }
}

/// [`Effect::ShuffleInto`]: "[player] shuffles [cards] into their library".
pub const fn shuffle_into(player: Players, cards: Objects) -> Effect {
    Effect::ShuffleInto { player, cards }
}

/// [`Effect::Dig`]: "[player] looks at the top [look] cards of their library", takes some
/// into their hand and puts the rest on the bottom.
pub const fn dig(player: Players, look: u8, take: Taken, rest: LibraryOrder) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(look),
        take,
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(rest),
    }
}

/// [`Taken::Choose`] of "put [n] of them into your hand", without revealing them, as Stock
/// Up's "Put two of them into your hand" takes. Usable where the count is known only as the
/// instruction resolves.
pub const fn taken_into_hand(n: u8) -> Taken {
    Taken::Choose(&INTO_HAND[n as usize])
}

/// The [`Choose`] of "you may reveal a [filter] card from among them and put it into your
/// hand", as Once Upon a Time and Narset, Parter of Veils say: name it in a static,
/// `Taken::Choose(&may_reveal_into_hand(filter))`.
pub const fn may_reveal_into_hand(filter: Filter) -> Choose {
    Choose::may_reveal_into_hand(filter)
}

/// [`Effect::Dig`] with a [`Taken::Choose`]: "[player] looks at the top [look] cards of their
/// library. Put [choose] from among them [somewhere]. Put the rest [rest]", as Collected
/// Company's "Look at the top six cards of your library. Put up to two creature cards with
/// mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of
/// your library in any order."
pub const fn dig_choose(
    player: Players,
    look: u8,
    choose: &'static Choose,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(look),
        take: Taken::Choose(choose),
        top: 0,
        top_optional: false,
        rest,
    }
}

/// [`Effect::Dig`] with a [`Taken::ChooseTotal`]: "[player] looks at the top [look] cards of
/// their library. Put any number of [choose] from among them [somewhere]. Put the rest [rest]".
/// Ao, the Dawn Sky.
pub const fn dig_choose_total(
    player: Players,
    look: u8,
    choose: &'static ChooseTotal,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(look),
        take: Taken::ChooseTotal(choose),
        top: 0,
        top_optional: false,
        rest,
    }
}

/// [`Taken::MayCastFreeBelow`]: "[player] looks at the top [look] cards of their library. You
/// may cast a spell with mana value less than [below] from among them without paying its mana
/// cost. Put the rest [rest]". Kiora, Sovereign of the Deep.
pub const fn dig_may_cast_free_below(
    player: Players,
    look: Amount,
    below: &'static Amount,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look,
        take: Taken::MayCastFreeBelow(below),
        top: 0,
        top_optional: false,
        rest,
    }
}

/// [`Taken::ChooseLooked`]: "[player] puts [choose] from among those cards [somewhere]. Put the
/// rest [rest]", of the `looked` cards that an earlier [`look_at`](super::look_at) of the same
/// effect showed them.
pub const fn choose_from_looked(
    player: Players,
    looked: u8,
    choose: &'static Choose,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(looked),
        take: Taken::ChooseLooked(choose),
        top: 0,
        top_optional: false,
        rest,
    }
}

/// [`Effect::Dig`] of a number worked out as it resolves: "look at the top [look] cards of
/// your library", take some into your hand and put the rest where `rest` names.
pub const fn dig_looking(player: Players, look: Amount, take: Taken, rest: LibraryRest) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look,
        take,
        top: 0,
        top_optional: false,
        rest,
    }
}

/// [`Effect::Dig`]: "[player] looks at the top [look] cards of their library", takes some
/// into their hand, puts `top` on top of their library in any order, and puts the rest on
/// the bottom.
pub const fn dig_with_top(
    player: Players,
    look: u8,
    take: Taken,
    top: u8,
    rest: LibraryOrder,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(look),
        take,
        top,
        top_optional: false,
        rest: LibraryRest::Bottom(rest),
    }
}

/// [`Effect::Dig`]: "[player] looks at the top [look] cards of their library", takes some
/// into their hand, puts up to `top` of them on top of their library in any order, and puts
/// the rest where `rest` names, as Thassa's Oracle ("Put up to one of them on top of your
/// library and the rest on the bottom of your library in a random order") and Devourer of
/// Destiny ("You may put one of those cards back on top of your library. Exile the rest.")
/// do.
pub const fn dig_up_to_top(
    player: Players,
    look: Amount,
    take: Taken,
    top: u8,
    rest: LibraryRest,
) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look,
        take,
        top,
        top_optional: true,
        rest,
    }
}

/// [`Effect::Dig`] with [`Taken::FaceDown`]: "[player] looks at the top [look] cards of
/// [library]'s library, exiles [n] of them face down, then puts the rest on the bottom of that
/// library in a random order", as Black Cat, Cunning Thief says of an opponent's library.
pub const fn dig_face_down(player: Players, library: &'static Players, look: u8, n: u8) -> Effect {
    Effect::Dig {
        player,
        library: Some(library),
        look: Amount::Fixed(look),
        take: Taken::FaceDown(n),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    }
}

/// [`Effect::Dig`]: "[player] looks at the top [look] cards of their library, then puts them
/// back in any order".
pub const fn reorder_top(player: Players, look: u8) -> Effect {
    Effect::Dig {
        player,
        library: None,
        look: Amount::Fixed(look),
        take: Taken::None,
        top: 0,
        top_optional: false,
        rest: LibraryRest::Top,
    }
}

/// [`Effect::Fateseal`] of one card: "[player] looks at the top card of [library]'s library
/// and may put it on the bottom of that library".
pub const fn fateseal(player: Players, library: Players) -> Effect {
    Effect::Fateseal {
        player,
        library,
        count: Amount::Fixed(1),
    }
}

/// The controller may reveal a matching card they own from outside the game and
/// put it into their hand.
pub const fn wish(filter: Filter) -> Effect {
    Effect::Wish { filter }
}

/// [`crate::KeywordEffect::WishOntoLibrary`] of any card: "you may put a card you own from outside
/// the game on top of your library".
pub const fn wish_onto_library() -> Effect {
    Effect::Keyword(&crate::KeywordEffect::WishOntoLibrary {
        filter: Filter::Any,
    })
}

/// [`Effect::Search`] for one card: "[player] searches their library for a [filter] card"
/// ([`Found`] says where the card goes and when the library is shuffled)
/// ([CR 701.23a](https://yawgatog.com/resources/magic-rules/#R70123a)): "To search for a
/// card in a zone, look at all cards in that zone (even if it's a hidden zone) and find
/// a card that matches the given description." When the search states a quality (a filter
/// other than [`Filter::Any`]), the player may find fewer, or none
/// ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)); otherwise they must
/// find as many as the library holds up to `count`. The filter is read for the player
/// searching. A measured or chosen X of zero still searches and shuffles. An instruction
/// to search for each creature exiled this way applies only to controllers of creatures
/// that were exiled.
pub const fn search(player: Players, filter: Filter, found: Found) -> Effect {
    Effect::Search {
        player,
        filter,
        count: Amount::Fixed(1),
        found,
    }
}

/// [`Effect::SearchZones`]: "[searcher] searches [owner]'s [zones] for any number of [filter]
/// cards", as Surgical Extraction searches "its owner's graveyard, hand, and library for any
/// number of cards with the same name as that card and exile them".
pub const fn search_zones(
    searcher: Players,
    owner: &'static Players,
    zones: &'static [Zone],
    filter: Filter,
    found: Found,
) -> Effect {
    Effect::SearchZones {
        searcher,
        owner,
        zones,
        filter,
        count: Amount::Fixed(u8::MAX),
        found,
        either: false,
    }
}

/// The search made by a typecycling ability. The ability borrows the effect so it can
/// use the same instructions as any other library search.
pub struct TypecyclingSearch(pub(crate) Effect);

/// Search your library for a card of the given type, reveal it, put it into your hand,
/// then shuffle. Pass a subtype, a single card type or supertype, or a conjunction of
/// these in the order they appear in the keyword (for example, basic then land).
///
/// The rule ([CR 702.29e]): "This type is usually a subtype (as in 'mountaincycling') but can be any
/// card type, subtype, supertype, or combination thereof (as in 'basic landcycling')."
///
/// [CR 702.29e]: https://yawgatog.com/resources/magic-rules/#R70229e
pub const fn typecycling_search(filter: Filter) -> TypecyclingSearch {
    assert!(
        is_typecycling_type(filter),
        "typecycling searches for a type"
    );
    TypecyclingSearch(search(Players::You, filter, Found::RevealToHand))
}

#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(crate) const fn is_typecycling_type(filter: Filter) -> bool {
    match filter {
        Filter::SubtypeWord(_) => true,
        Filter::Types(types) => types.0.is_power_of_two(),
        Filter::Supertypes(types) => types.0.is_power_of_two(),
        Filter::All(parts) => {
            let mut i = 0;
            while i < parts.len() {
                if !is_typecycling_type(parts[i]) {
                    return false;
                }
                i += 1;
            }
            i != 0
        }
        Filter::Any
        | Filter::Keywords(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::ManaCostHasX
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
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
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Historic
        | Filter::Targets { .. }
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Not(_)
        | Filter::AnyOf(_)
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => false,
    }
}

/// [`Effect::Draw`]: "[player] draws [count] cards".
pub const fn draw(player: Players, count: u8) -> Effect {
    Effect::Draw {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::Discard`]: "[player] discards [count] cards".
pub const fn discard(player: Players, count: u8) -> Effect {
    Effect::Discard {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::DiscardCards`]: the owners of the chosen cards discard them.
pub const fn discard_cards(cards: Objects) -> Effect {
    Effect::DiscardCards(cards)
}

/// [`Effect::DiscardUpTo`]: "[player] may discard up to [count] cards".
pub const fn discard_up_to(player: Players, count: u8) -> Effect {
    Effect::DiscardUpTo {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::DiscardAtRandom`]: "[player] discards [count] cards at random".
pub const fn discard_at_random(player: Players, count: Amount) -> Effect {
    Effect::DiscardAtRandom { player, count }
}

/// [`Effect::Mill`]: "[player] mills [count] cards".
pub const fn mill(player: Players, count: u8) -> Effect {
    Effect::Mill {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::Scry`]: "[player] scries [count]".
pub const fn scry(player: Players, count: u8) -> Effect {
    Effect::Scry {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::Surveil`]: "[player] surveils [count]".
pub const fn surveil(player: Players, count: u8) -> Effect {
    Effect::Surveil {
        player,
        count: Amount::Fixed(count),
    }
}

/// [`Effect::Explore`]: "[permanents] explore".
pub const fn explore(permanents: Objects) -> Effect {
    Effect::Explore(permanents)
}

/// [`Effect::ManifestDread`]: "[player] manifests dread".
pub const fn manifest_dread(player: Players) -> Effect {
    Effect::ManifestDread(player)
}
