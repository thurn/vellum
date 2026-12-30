//! The full rules of the variants of [`Governed`] that let a player play cards
//! from exile, one section for each variant. The module holds no code: the variants' doc comments
//! link here so that the enum stays short.
//!
//! # `CastExiledWithThis`
//!
//! "You may cast cards exiled with this creature."
//!
//! "You may cast cards exiled with this creature": a permission to cast each card its linked
//! abilities exiled ([CR 607.2a]), for as long as the card stays in exile, this permanent stays
//! on the battlefield and the static ability's condition holds. Its terms are on
//! [`ExiledCasts`]. Made with [`When::AsUsual`] for "you". Azula, Cunning Usurper and
//! Valgavoth, Terror Eater.
//!
//! # `CastOwnedExiledWithThis`
//!
//! "You may cast [spells] from among cards you own exiled with this creature."
//!
//! "You may cast [spells] from among cards you own exiled with this creature": as
//! [`Governed::CastExiledWithThis`], for the cards its controller owns and the faces that
//! `spells` accepts, with the counters each permanent cast this way enters with
//! ([`ExiledCasts::enters_with`]). Intrepid Paleontologist.
//!
//! # `PlayExiledFreeOnceOnYourTurn`
//!
//! "Once during each of your turns, you may play a land or cast a spell from among the cards
//! exiled with this permanent without paying its mana cost.": as
//! [`Governed::CastExiledWithThis`], but its controller plays one card for each permanent that
//! says it on each of their turns, and casts a spell only for nothing ([CR 118.9]): "An
//! alternative cost is a cost listed in a spell's text, or applied to it from another effect,
//! that its controller may pay rather than paying the spell's mana cost." So X is 0 (see
//! CR 107.3b), and additional costs are still paid. The card is played with its normal timing.
//! The permanent remembers the use for the turn, whatever becomes of the spell. Made with
//! [`When::AsUsual`] for "you". Hauken's Insight.
//!
//! # `PlayLinkedOneSpellPerTurn`
//!
//! "You may play lands" and one spell each turn from among them.
//!
//! "You may play lands from among cards exiled with this enchantment. You may cast spells from
//! among cards exiled with this enchantment. You can't cast more than one spell this way each
//! turn.": as [`Governed::CastExiledWithThis`] with its lands, for the cards' own costs and with
//! their normal timing, but each permanent that says it lets a player cast one spell each turn,
//! whoever's turn it is. A land played this way is no spell, so it neither uses the cast nor needs
//! it, and still counts as one of the player's land plays ([CR 305.2]). A spell cast this way has
//! been cast even if it is countered. "You" is the permanent's controller ([CR 109.5]), so a player
//! who gains control of it has not cast a spell this way yet. Made with [`When::AsUsual`] for
//! "you". Hedonist's Trove.
//!
//! # `PlayExiledWithThis`
//!
//! "You may play cards exiled with this Class, and you may spend mana as though it were mana of any
//! color to cast those spells" ([CR 609.4b]), so `{C}` still asks for its own mana.
//!
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
//!
//! # `LinkedCast`
//!
//! Cast matching linked cards within turn, owner, value and cost limits.
//!
//! "You may cast [spells] from among cards [you own] exiled with this permanent [this turn]", with
//! the limits and costs that [`LinkedCast`](super::LinkedCast) lists: as
//! [`Governed::CastExiledWithThis`], with each spell's normal timing and never a land. One that asks
//! for a cost beside the spell's others makes each cast a way of its own
//! ([`AddedGrant`](crate::AddedGrant)), so the cost is chosen and paid with the rest ([CR 601.2h]):
//! "Unpayable costs can't be paid." One that casts for nothing once each turn is used as the player
//! begins to cast the spell, so a spell that is countered has used it. A permanent that leaves and
//! returns is a new object ([CR 400.7]), which exiled none of the cards. Only a static ability of a
//! permanent says one. Made with [`When::AsUsual`] for "you". Dawnhand Dissident and Maralen, Fae Ascendant.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
//!
//! # `PlayExiledWithThisForLess`
//!
//! "Play cards exiled with this. Spells cast this way cost {N} less".
//!
//! "You may play cards exiled with [this]. Spells you cast this way cost {N} less to cast.": as
//! [`Governed::CastExiledWithThis`] with its lands, for the cards' own costs less N generic mana, N
//! from 1 to 5. The total cost is reduced after its increases ([CR 601.2f]), and only of a spell
//! cast under this permission. A resolving ability starts it with
//! [`Effect::ChangeRule`](crate::Effect::ChangeRule) "until end of turn" and names its own source, so
//! it lasts though that permanent leaves, and it lets the player play the cards the permanent exiles
//! later in the turn too ([CR 611.2c]): "it can affect objects that weren't affected when that
//! continuous effect began." No static ability says it. Made with [`When::AsUsual`] for "you".
//! Urianger Augurelt.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//!
//! # `PlayOneExiledWithThis`
//!
//! "You may play a card exiled with this": one card, ending the resolved permission once played.
//!
//! "You may play a card exiled with [this]": as [`Governed::CastExiledWithThis`] with its lands,
//! for the card's own costs and with its normal timing, but for a single card (land or spell). A
//! resolving ability starts it with [`Effect::ChangeRule`](crate::Effect::ChangeRule) "until end
//! of turn" and names its own source, so it lasts though that permanent leaves, reads the source's
//! linked exiled cards live ([CR 611.2c]), and ends as soon as a card is played under it. No
//! static ability says it. Made with [`When::AsUsual`] for "you". Raphael, Most Attitude.
//!
//! # `CastOneExiledWithThis`
//!
//! "You may cast a creature spell from among cards exiled with [this]": one spell that the filter
//! accepts, read of the face being cast, for its own costs and with its normal timing. A resolving
//! ability starts it with [`Effect::ChangeRule`](crate::Effect::ChangeRule) "until end of turn" and
//! names its own source, so it lasts though that permanent leaves, reads the source's linked exiled
//! cards live ([CR 611.2c]), and ends as soon as a spell is cast under it. Each ability that
//! resolves starts a permission of its own. No static ability says it. Made with [`When::AsUsual`]
//! for "you". Serpent's Soul-Jar.
//!
//! # `PlayOwnedExiledWithThis`
//!
//! "You may play cards you own exiled with this."
//!
//! "You may play cards you own exiled with [this]": as [`Governed::CastExiledWithThis`] with its
//! lands, for the cards' own costs and with their normal timing, but only for the cards that the
//! player owns, whoever controlled the permanent as it exiled them. A resolving ability starts it
//! with [`Effect::ChangeRule`](crate::Effect::ChangeRule) "until end of turn" and names its own
//! source, so it lasts though that permanent leaves, and it lets the player play the cards the
//! permanent exiles later in the turn too ([CR 611.2c]). No static ability says it. Made with
//! [`When::AsUsual`] for "you". Kayla's Music Box.
//!
//! # `CastOncePerType`
//!
//! "For each nonland card type, you may cast a spell of that type from among these exiled cards
//! without paying its mana cost": one free spell per nonland card type from this exile group.
//!
//! "For each nonland card type, you may cast a spell of that type from among [objects] without
//! paying its mana cost": a resolving spell or ability starts it with
//! [`Effect::ChangeRule`](crate::Effect::ChangeRule) for its stated duration ([CR 611.2a]). It
//! links the exiled cards of that effect once, so a second resolution or copy tracks its own exile
//! group and its own unused nonland card types. Each cast under it is free (an alternative cost,
//! see [CR 601.2b] and [CR 601.2f]), follows normal timing, and cannot play lands (see CR 305.9).
//! A spell with several unused nonland card types has its caster choose one as it is begun, and
//! only that type is consumed when the spell becomes cast. A card that leaves exile is no longer
//! in the group ([CR 400.7]). Aminatou's Augury.
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
//!
//! # `PlayOwnExiledWithThis`
//!
//! "Each player may play the cards they exiled with this".
//!
//! "Each player may look at cards they exiled with this enchantment, and they may play lands and
//! cast spells from among those cards.": as [`Governed::CastExiledWithThis`] with its lands, for
//! the cards' own costs and with their normal timing, but each player it applies to plays only the
//! cards that they exiled themselves, whoever controls the permanent. The instruction that exiles a
//! card lets the player who exiled it look at it
//! ([`PlayersEffect::ExileOpponentTopFaceDown`](crate::PlayersEffect::ExileOpponentTopFaceDown)),
//! which they may do while it stays exiled ([CR 406.3]), so that look tells whose card it is. Made
//! with [`When::AsUsual`]. Shared Fate.
//!
//! # `PlayOwnExiledThisTurn`
//!
//! The same, of cards they exiled with it this turn.
//!
//! "Each player may play lands and cast spells from among cards they exiled with this artifact this
//! turn.": as [`Governed::PlayOwnExiledWithThis`], but only on the turn a card was exiled, and the
//! cards are exiled face up. [`Effect::ExileLinked`](crate::Effect::ExileLinked) exiles them: the
//! player who exiled a card is the one whose event the ability replaces ("that player exiles that
//! card"), or the ability's controller, and the card remembers them for the turn. Made with
//! [`When::AsUsual`]. Uba Mask.
//!
//! # `OneForeignCastFromLinkedExile`
//!
//! "On their turn each player may cast one linked card they do not own, spending mana of any type."
//!
//! "During each player's turn, that player may cast a spell from among the cards they don't own
//! exiled with [this], and mana of any type can be spent to cast it.": as
//! [`Governed::CastExiledWithThis`], with each spell's normal timing and never a land, but for the
//! player whose turn it is, whoever controls the permanent, and only for cards that another player
//! owns. Each permanent that says it lets that player cast one spell on the turn, from among the
//! cards it exiled itself. The use is kept on the permanent for the player and the turn, so a spell
//! that is countered has used it, and a permanent that leaves and returns is a new object
//! ([CR 400.7]) that exiled none of the cards. Made with [`When::AsUsual`] for each player. Ian
//! Malcolm, Chaotician.
//!
//! # `LinkedPlayOnOwnTurn`
//!
//! "On their turn each player may play one linked card, spending mana as though it were mana of any
//! color."
//!
//! "During each player's turn, that player may play a land or cast a spell from among cards exiled
//! with [this], and they may spend mana as though it were mana of any color to cast that spell.": as
//! [`Governed::OneForeignCastFromLinkedExile`], whoever owns the cards, for one land or one spell and
//! not one of each. A land is played as one of the player's land plays ([CR 305.2]), and `{C}` still
//! asks for its own mana ([CR 609.4b]). An ability linked to it says what the play does
//! ([`Trigger::plays_this_way`](crate::Trigger::plays_this_way)): "When they do, exile the top card
//! of their library." Made with [`When::AsUsual`] for each player. Share the Spoils.
//!
//! # `PlayFromExile`
//!
//! "You may play cards you don't own with stash counters on them from exile": a permission to
//! play each exiled card that the filter accepts, whoever exiled it, for as long as this
//! permanent stays on the battlefield and the static ability's condition holds ([CR 601.3]):
//! "A player can begin to cast a spell only if a rule or effect allows that player to cast it
//! and no rule or effect prohibits that player from casting it." To play a card is to play it
//! as a land or cast it ([CR 701.18a]). The filter is read for the permanent's controller.
//! With `any_mana`, "mana of any type can be spent to cast those spells". Made with
//! [`When::AsUsual`] for "you", as Tinybones, Bauble Burglar says it during your turn.
//!
//! # `CastFromExile`
//!
//! "You may cast spells from among cards in exile your opponents own with ice counters on them":
//! as [`Governed::PlayFromExile`], for spells alone, so no land card is played under it. With
//! `snow_as_any_color`, "you may spend mana from snow sources as though it were mana of any color
//! to cast those spells" ([CR 609.4b]): snow mana of any type pays each colored and hybrid symbol,
//! `{C}` still asks for colorless mana, and other mana pays what its own type does. A spell cast
//! under another permission gains nothing. Draugr Necromancer.
//!
//! # `PlayFromExileOnceEachTurn`
//!
//! "Once each turn, you may play a card from exile with a collection counter on it if it was
//! exiled by an ability you controlled": as [`Governed::PlayFromExile`], for the cards the filter
//! accepts that an ability exiled while the permanent's controller controlled it
//! ([CR 109.5]: "The words “you” and “your” on an object refer to the object’s controller"),
//! whichever object the ability was of. Each permanent that says it lets its controller play one
//! such card each turn, a land or a spell, whoever's turn it is, as
//! [`Governed::CastFromLibraryTopOnceEachTurn`] does. With `any_color`, "you may spend mana as
//! though it were mana of any color to cast it" ([CR 609.4b]), which pays no `{C}`. Only a static
//! ability says it. Evelyn, the Covetous.
//!
//! # `PlayFromYourExile`
//!
//! "You may play lands and cast noncreature spells from among cards you exiled that have fetch
//! counters on them, and you may spend mana as though it were mana of any color to cast those
//! spells": as [`Governed::PlayFromExile`], for the cards the filter `cards` accepts that a spell or
//! ability exiled while the permanent's controller controlled it ([CR 109.5]), whichever object it
//! was, so the permission covers cards exiled before this permanent entered. Each land card among
//! them can be played, whatever other types it has. `spells` is asked of the face being cast, so the
//! noncreature face of a creature card can be cast. The mana pays no `{C}` ([CR 609.4b]). Only a
//! static ability says it. Haldan, Avid Arcanist.
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//! [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
//! [CR 701.18a]: https://yawgatog.com/resources/magic-rules/#R70118a
//!
//! # `LookAtExiledWithThis`
//!
//! "You may look at cards exiled with this creature."
//!
//! "You may look at cards exiled with this creature": lets the controller of the permanent look
//! at the face-down cards its linked abilities exiled ([CR 406.3], [CR 607.2a]). A player who
//! was once allowed to look keeps that permission while the card stays exiled. Made with
//! [`When::AsUsual`] for "you".
//!
//! [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

// The names that the sections link to.
#[cfg(doc)]
use super::{ExiledCasts, Governed, When};
