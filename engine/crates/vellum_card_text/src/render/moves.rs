//! Templates for instructions that move an object by what happens to it: it is countered,
//! destroyed, returned, put into a graveyard, or found by a search of a library or outside
//! the game. Where it goes is named by `zones.rs`'s words for a zone and its owner.

mod attached;
mod counter;
mod graveyard;
mod own_library;
mod search;

use super::Ctx;
use super::filters::Kind;
use super::words::counted;
use super::zones::owners;
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Found, LibraryOrder, LibraryRest, Objects, Players, Quality};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Act, TriggerEvent};

impl Ctx {
    /// "Look at the top four cards of your library. Exile one of them face down and put the rest
    /// on the bottom of your library in a random order.", or of another player's library, "look
    /// at the top nine cards of target opponent's library, exile two of them face down, then
    /// put the rest on the bottom of their library in a random order", or of all it looks at, "looks
    /// at the top card of that player's library and exiles it face down".
    pub(super) fn dig_face_down(
        &mut self,
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        n: u8,
        rest: LibraryRest,
    ) -> Vec<String> {
        let cards = super::words::number(n);
        self.plural = n != 1;
        if let Some(&library) = library
            && library != player
        {
            return vec![self.clause(player, ("look", "looks"), |c| {
                let top = c.top_cards(library, look);
                let exile = c.verb("exile", "exiles");
                // With every card exiled, there is no rest to put anywhere.
                if look == Amount::Fixed(n) {
                    let them = if n == 1 { "it" } else { "them" };
                    return format!("at {top} and {exile} {them} face down");
                }
                let put = c.verb("put", "puts");
                let rest = dig_rest_place(rest, "their");
                format!("at {top}, {exile} {cards} of them face down, then {put} the rest {rest}")
            })];
        }
        let looks = self.clause(player, ("look", "looks"), |c| {
            format!("at {}", c.top_cards(player, look))
        });
        let exile = self.clause(player, ("exile", "exiles"), |c| {
            let put = c.verb("put", "puts");
            let library = c.possessive(player);
            let rest = dig_rest_place(rest, &library);
            format!("{cards} of them face down and {put} the rest {rest}")
        });
        vec![looks, exile]
    }

    /// "Put a card from among those cards into your hand", of the cards milled before.
    fn milled_card_to_hand(&mut self, bounce: &Effect) -> Option<String> {
        if !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some("put a card from among those cards into your hand".to_owned())
    }

    /// A player chooses a permanent they control, then returns it to its owner's hand.
    pub(super) fn chosen_return_to_hand(
        &mut self,
        choose: &Effect,
        bounce: &Effect,
    ) -> Option<String> {
        let Effect::Choose {
            player,
            among,
            optional,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        // "Put your commander into your hand from the command zone", as Command Beacon says
        // ([`crate::phrases::PUT_YOUR_COMMANDER_INTO_YOUR_HAND`]).
        if *among == crate::your_commander_in_command_zone()
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
        {
            return Some("put your commander into your hand from the command zone".to_owned());
        }
        if *among == Objects::Carried
            && let Some(clause) = self.dealer_return(*player, *optional, bounce)
        {
            return Some(clause);
        }
        // "Whenever you manifest dread, put a card you put into your graveyard this way into your
        // hand": the trigger records one card, or two.
        if *among == Objects::TriggeredOn
            && !optional
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
            && let Some(TriggerEvent::Acts(acts)) = self.trigger.map(|trigger| trigger.event)
            && acts.has(Act::ManifestsDread)
        {
            return Some(
                "put a card you put into your graveyard this way into your hand".to_owned(),
            );
        }
        if (*among, *optional, *player) == (Objects::Milled, false, Players::You) {
            return self.milled_card_to_hand(bounce);
        }
        let (among, other) = if let Objects::Other(inner) = *among {
            (*inner, true)
        } else {
            (*among, false)
        };
        // "Return another permanent card from your graveyard to your hand", where the instruction
        // before may have put one there.
        let (among, another) = if let Objects::ExceptThoseOf(inner, &Players::You) = among {
            (*inner, true)
        } else {
            (among, false)
        };
        // "Return a permanent card from your graveyard to your hand": a choice, not a target.
        if let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: &Players::You,
            filter,
        } = among
            && *player == Players::You
            && !other
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
        {
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            self.may |= optional;
            return Some(self.clause(*player, ("return", "returns"), |ctx| {
                let kind = Kind::Card(None);
                let noun = ctx.noun(filter, kind);
                let card = if another {
                    format!("another {}", noun.singular(kind))
                } else {
                    noun.indefinite(kind)
                };
                format!("{card} from your graveyard to your hand")
            }));
        }
        if another {
            return None;
        }
        let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players,
            filter,
        } = among
        else {
            return None;
        };
        if *player != *players || !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(*player, ("return", "returns"), |ctx| {
            let kind = Kind::Permanent;
            let noun = ctx.noun(filter, kind);
            let perm = if other {
                format!("another {}", noun.singular(kind))
            } else {
                noun.indefinite(kind)
            };
            let control = if *player == Players::You {
                "you control"
            } else {
                "they control"
            };
            format!("{perm} {control} to its owner's hand")
        }))
    }

    /// Ad Nauseam and Pain Seer: "Reveal the top card of your library and put that card into
    /// your hand." The card is in its owner's library, and the hand it goes to is the
    /// owner's, who is the player who revealed it.
    pub(super) fn revealed_top_into_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Reveal(Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::Fixed(1),
            }),
            Effect::ReturnToHand(Objects::Those),
            ..,
        ] = effects
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.revealed_card = true;
        Some(vec![
            "reveal the top card of your library and put that card into your hand".to_owned(),
        ])
    }

    /// Whether an ability of the face exiles every creature this one blocked.
    fn exiles_what_it_blocked(&self) -> bool {
        let blocked = Objects::BlockedEarlierBy(&Objects::This);
        (self.face.into_iter().flat_map(|face| face.abilities)).any(|ability| {
            matches!(ability.body(), crate::Behavior::Data(effect)
            if effect.any(&|instruction| {
                matches!(instruction, Effect::ExileLinked(objects) if *objects == blocked)
            }))
        })
    }

    /// Whether the face exiles cards with this object by more than one instruction, so that
    /// "the exiled cards" may be several.
    fn exiles_several(&self) -> bool {
        let exiles = std::cell::Cell::new(0);
        for ability in self.face.into_iter().flat_map(|face| face.abilities) {
            if let crate::Behavior::Data(effect) = ability.body() {
                effect.any(&|instruction| {
                    if matches!(instruction, Effect::ExileLinked(_))
                        || exiles_by_search(instruction)
                    {
                        exiles.set(exiles.get() + 1);
                    }
                    false
                });
            }
        }
        exiles.get() > 1
    }

    /// Whether this ability reveals a card at random from a hand and then changes
    /// permanents, so that "its" would read as one of those.
    pub(in crate::render) fn changes_by_a_card_shown_at_random(&self) -> bool {
        let Some(ability) = self.ability else {
            return false;
        };
        let crate::Behavior::Data(effect) = ability.body() else {
            return false;
        };
        effect.any(&|effect| {
            matches!(
                effect,
                Effect::ChooseAtRandom(Objects::InZoneOf {
                    zone: Zone::Hand,
                    ..
                })
            )
        }) && effect.any(&|effect| matches!(effect, Effect::Reveal(Objects::Those)))
            && effect.any(&|effect| matches!(effect, Effect::Modify { .. }))
    }

    /// Whether a search of the face exiles a card with this object ([`Found::ExileWithThis`],
    /// or [`Found::ExileFaceDown`]).
    pub(in crate::render) fn searches_into_exile(&self) -> bool {
        let mut abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities.any(|ability| {
            matches!(ability.body(), crate::Behavior::Data(effect) if effect.any(&exiles_by_search))
        })
    }

    /// Whether this ability's search leaves the one card it finds in the library for the
    /// instructions after it ([`Found::KeepWithoutShuffle`]). A search repeated for each of
    /// several objects finds several cards.
    pub(in crate::render) fn holds_searched_card(&self) -> bool {
        let holds = |instruction: &Effect| {
            matches!(
                instruction,
                Effect::Search {
                    found: Found::KeepWithoutShuffle,
                    count: Amount::Fixed(1),
                    ..
                }
            )
        };
        self.ability.is_some_and(|ability| {
            matches!(ability.body(), crate::Behavior::Data(Effect::Sequence(steps))
                if steps.iter().any(holds))
        })
    }

    /// Whether this ability chooses at random among the cards that a search of the face
    /// exiled with this object.
    pub(in crate::render) fn chooses_searched_exile_at_random(&self) -> bool {
        let chooses = |instruction: &Effect| {
            matches!(instruction, Effect::ChooseAtRandom(Objects::ExiledWithThis))
        };
        self.searches_into_exile()
            && self.ability.is_some_and(|ability| {
                matches!(ability.body(), crate::Behavior::Data(effect) if effect.any(&chooses))
            })
    }

    /// Whether an additional cost of the face exiles an object, which is exiled with the permanent
    /// its spell becomes (see CR 607.2q).
    fn cost_exiles(&self) -> bool {
        (self.face.into_iter().flat_map(|face| face.additional_cost))
            .any(|part| matches!(part, crate::CostPart::Chosen(crate::CostAction::Exile, _)))
    }

    /// Whether `objects` is a battlefield set whose wording uses "each" because its filter compares
    /// a stat against a computed amount.
    fn each_by_amount(objects: Objects) -> bool {
        matches!(
            objects,
            Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            } if filter.reads_amount().is_some()
        )
    }

    /// "Put all exiled cards you own with intel counters on them into your hand": the cards their
    /// owner has in exile, all of which go to that player's hand.
    pub(super) fn own_exiled_with_counters(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Exile,
            filter: Filter::All(&[Filter::Owned(&Players::You), ..]),
        } = objects
        else {
            return None;
        };
        let what = self.objects(objects);
        let what = what.replacen(" in all exiles", "", 1);
        let what = what.replacen("all cards", "all exiled cards", 1);
        Some(format!("put {what} into your hand"))
    }

    /// "Return all Auras attached to target permanent you own to their owners' hands".
    pub(super) fn return_attached_to_target(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: crate::Zone::Battlefield,
            filter: crate::Filter::All(&[moved, crate::Filter::AttachedTo(&Objects::Target(n))]),
        } = objects
        else {
            return None;
        };
        let host = self.target(n)?;
        let many = self.noun(moved, Kind::Permanent).plural(Kind::Permanent);
        Some(format!(
            "return all {many} attached to {host} to their owners' hands"
        ))
    }

    /// "Return target creature to its owner's hand".
    pub(super) fn return_to_hand(&mut self, objects: Objects) -> Vec<String> {
        self.note_returned(objects);
        // "If it's a creature card, put it into your hand": the card revealed from your library.
        if objects == Objects::Those && self.revealed_yours {
            return vec![self.acts(("put", "puts"), objects, " into your hand")];
        }
        if let Some(said) = (self.returns_what_was_put_there(objects, "to your hand"))
            .or_else(|| self.return_several_to_hand(objects))
            .or_else(|| self.returns_to_your_hand(objects))
            .or_else(|| self.all_creatures_except(objects))
            .or_else(|| self.put_milled_into_hand(objects))
            .or_else(|| self.returns_those_discarded(objects))
            .or_else(|| self.each_player_returns_all(objects, "their hand"))
        {
            return vec![said];
        }
        if objects == Objects::Carried && self.put_from_your_hand {
            return vec![self.acts(("return", "returns"), objects, " to your hand")];
        }
        // "Return this card from your graveyard to your hand": a card goes to its
        // owner's graveyard (CR 404.1), so "your" names the card's owner.
        // "If this card is in your graveyard, ... return this card to your hand": the trigger
        // has said where it is.
        if objects == Objects::This && self.said_buried {
            return vec![self.acts(("return", "returns"), objects, " to your hand")];
        }
        if objects == Objects::This && self.in_graveyard {
            return vec![self.acts(
                ("return", "returns"),
                objects,
                " from your graveyard to your hand",
            )];
        }
        // "Return target land card from your graveyard to your hand": the cards a target in
        // its controller's own graveyard names are theirs.
        if self.own_graveyard_target(objects)
            || self.put_into_your_graveyard(objects)
            || self.own_exiled_target(objects)
            || self.your_own_creature_died(objects)
            || objects == Objects::VoteLeaders
        {
            return vec![self.acts(("return", "returns"), objects, " to your hand")];
        }
        // "Return the exiled card to its owner's hand", as Ugin's Labyrinth says of the card its
        // imprint ability exiled.
        if objects == Objects::ExiledWithThis {
            // Its cost exiled one of them (Fear of Abduction).
            if self.cost_exiles() {
                return vec!["put each card exiled with it into its owner's hand".to_owned()];
            }
            if self.searches_into_exile() {
                let rest = |_: &mut Self| "the exiled card into its owner's hand".to_owned();
                return vec![self.clause(Players::You, ("put", "puts"), rest)];
            }
            if self.exiles_several() {
                return vec!["return the exiled cards to their owners' hands".to_owned()];
            }
            return vec!["return the exiled card to its owner's hand".to_owned()];
        }
        // A card of yours that was exiled is put into your hand, not returned: "Put the exiled
        // card into your hand if it wasn't cast this way."
        if objects == Objects::Each
            && let Some(each) = &self.each
            && each.yours
        {
            return vec![format!("put {} into your hand", each.reference)];
        }
        // "Choose two target creatures controlled by different players. Return those creatures
        // to their owners' hands."
        if let Objects::Target(spec) = objects
            && (self.targets.get(spec.index()))
                .is_some_and(|spec| spec.different == Some(Quality::Controller))
        {
            let chosen = self.objects(objects);
            return vec![
                format!("choose {chosen}"),
                "return those creatures to their owners' hands".to_owned(),
            ];
        }
        // "Return all permanent cards from your graveyard to your hand": every card of a kind
        // in your graveyard is yours (CR 404.1).
        if let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            ..
        } = objects
        {
            let said = self.objects(objects);
            let cards = said.strip_suffix(" in your graveyard").unwrap_or(&said);
            let cards = cards.strip_prefix("all ").unwrap_or(cards);
            return vec![format!(
                "return all {cards} from your graveyard to your hand"
            )];
        }
        // "Return target card from an opponent's graveyard to their hand."
        let to = if self.opponents_graveyard_target(objects) {
            "their hand".to_owned()
        } else if self.is_plural(objects)
            && self.all_you_control(objects)
            // "Return any number of target ... permanents you control to their owners'
            // hands": only a fixed or bounded choice is said with "their owner's hand".
            && !self.any_number_of_targets(objects)
        {
            "their owner's hand".to_owned()
        } else if self.opponents_graveyard_targets(objects) {
            "their hand".to_owned()
        } else {
            let others = matches!(objects, Objects::Other(&Objects::All { filter, .. })
            if !super::references::mentions_owner(filter)
                // "Return each other permanent that entered this turn to its owner's
                // hand" speaks of each one.
                && !matches!(filter, Filter::All(parts) if parts.contains(&Filter::EnteredThisTurn))
                && !self.all_you_control(Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            }));
            owners(
                others || (self.is_plural(objects) && !Self::each_by_amount(objects)),
                "hand",
            )
        };
        vec![self.acts(("return", "returns"), objects, &format!(" to {to}"))]
    }

    /// "Return that card to the battlefield", with "transformed" for its back face
    /// and a controller when the text names one.
    pub(super) fn return_to_battlefield(
        &mut self,
        objects: Objects,
        transformed: bool,
        under: Option<Players>,
    ) -> Vec<String> {
        if let Some(said) = self.returns_from_every_graveyard(objects, transformed, under) {
            return vec![said];
        }
        let how = if transformed { " transformed" } else { "" };
        self.returned(objects, how, under)
    }

    /// [`Ctx::return_to_battlefield`], where `how` is how the cards enter: " transformed", " tapped
    /// and transformed", " converted" or nothing.
    pub(super) fn returned(
        &mut self,
        objects: Objects,
        how: &str,
        under: Option<Players>,
    ) -> Vec<String> {
        let transformed = !how.is_empty();
        // "Return all cards exiled with it", where what was exiled was every creature of a
        // group, so none of them is "the exiled card".
        if !transformed
            && under.is_none()
            && objects == Objects::ExiledWithThis
            && self.exiles_what_it_blocked()
        {
            return vec![
                "return all cards exiled with it to the battlefield under their owners' control"
                    .to_owned(),
            ];
        }
        if !transformed
            && under.is_none()
            && let Some(said) = self.returns_all_from_your_graveyard(objects)
        {
            return vec![said];
        }
        if !transformed
            && under.is_none()
            && let Some(said) = self.returns_what_was_put_there(objects, "to the battlefield")
        {
            return vec![said];
        }
        // "Return this card from your graveyard to the battlefield": a card goes to its
        // owner's graveyard (CR 404.1), and a triggered ability of an object with no
        // controller is its owner's (CR 113.8), so "your" names the card's owner, under whose
        // control it returns.
        if objects == Objects::This && self.in_graveyard && !transformed {
            let rest = " from your graveyard to the battlefield";
            return vec![self.acts(("return", "returns"), objects, rest)];
        }
        // "Each player returns to the battlefield all cards they own exiled with it" (Parallax
        // Wave, Parallax Tide): the cards exiled with this permanent that any player owns, each
        // returning under its owner's control.
        if under.is_none()
            && !transformed
            && let Objects::Matching(Objects::ExiledWithThis, Filter::Owned(Players::EachPlayer)) =
                objects
        {
            return vec![
                "each player returns to the battlefield all cards they own exiled with it"
                    .to_owned(),
            ];
        }
        // "Return each creature card exiled with this land to the battlefield under its
        // owner's control".
        if under.is_none()
            && !transformed
            && let Objects::Matching(&Objects::ExiledWithThis, filter) = objects
        {
            let card = Kind::Card(None);
            let noun = self.noun(filter, card).singular(card);
            return vec![format!(
                "return each {noun} exiled with {} to the battlefield under its owner's control",
                self.this
            )];
        }
        // "Return target creature card from your graveyard to the battlefield": a permanent
        // enters under the control of the player who put it there unless the effect says
        // otherwise (CR 110.2), and a card from your own graveyard is yours.
        let implicit_owner = under.is_none() && self.own_graveyard_target(objects);
        let plural = self.is_plural(objects);
        let clause = self.acts(("return", "returns"), objects, "").replacen(
            " in all graveyards",
            " from all graveyards",
            1,
        );
        // "Return all cards exiled with it to the battlefield".
        let clause = clause.replacen(
            "return the cards exiled with",
            "return all cards exiled with",
            1,
        );
        let control = match under {
            Some(player) => format!("{} control", self.possessive(player)),
            None if implicit_owner => {
                return vec![format!(
                    "{} to the battlefield{how}",
                    total_before_graveyard(&clause)
                )];
            }
            None => owners(plural, "control"),
        };
        vec![format!("{clause} to the battlefield{how} under {control}")]
    }

    /// "Return it to the battlefield transformed under its owner's control". With counters,
    /// Oracle text says "put": "put it onto the battlefield transformed under its owner's
    /// control with a finality counter on it".
    pub(super) fn return_transformed(
        &mut self,
        cards: Objects,
        tapped: bool,
        under: Option<Players>,
        counters: Option<(CounterKind, u8)>,
    ) -> Vec<String> {
        let Some((kind, n)) = counters else {
            let how = if tapped {
                " tapped and transformed"
            } else {
                " transformed"
            };
            return self.returned(cards, how, under);
        };
        let name = kind.name();
        let what = counted(n, &format!("{name} counter"), &format!("{name} counters"));
        let plural = self.is_plural(cards);
        let control = under.map_or_else(
            || owners(plural, "control"),
            |player| format!("{} control", self.possessive(player)),
        );
        let on = if plural { "each of them" } else { "it" };
        // "Return it to the battlefield tapped and transformed under its owner's control with
        // three time counters on it" (Ojer Pakpatiq, Deepest Epoch).
        if tapped {
            let rest = format!(
                " to the battlefield tapped and transformed under {control} with {what} on {on}"
            );
            return vec![self.acts(("return", "returns"), cards, &rest)];
        }
        let rest = format!(" onto the battlefield transformed under {control} with {what} on {on}");
        vec![self.acts(("put", "puts"), cards, &rest)]
    }

    /// "Exile Shiva, then return it to the battlefield", the last chapter of a Saga that
    /// returns itself. It names no controller: a returned card is its owner's by default.
    pub(super) fn chapter_self_return(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        (self.ability.is_some_and(|a| a.chapter_numbers().is_some())
            && matches!(effect, Effect::Exile(Objects::This))
            && matches!(next, Effect::ReturnToBattlefield(Objects::Those)))
        .then(|| {
            format!(
                "{}, then return it to the battlefield",
                self.effect(effect).join(". ")
            )
        })
    }
}

/// The destination of cards left over from a dig.
pub(super) fn dig_rest_place(rest: LibraryRest, library: &str) -> String {
    match rest {
        LibraryRest::Bottom(LibraryOrder::Any) => {
            format!("on the bottom of {library} library in any order")
        }
        LibraryRest::Bottom(LibraryOrder::Random) => {
            format!("on the bottom of {library} library in a random order")
        }
        LibraryRest::Top => format!("on top of {library} library in any order"),
        LibraryRest::Graveyard => format!("into {library} graveyard"),
        LibraryRest::Exile => "into exile".to_owned(),
        LibraryRest::Hand => format!("into {library} hand"),
        LibraryRest::Shuffled => format!("back into {library} library"),
        LibraryRest::TopOrBottom => format!("on the top or bottom of {library} library"),
    }
}

/// Whether `instruction` is a search that exiles what it finds with its source.
fn exiles_by_search(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::Search {
            found: Found::ExileWithThis | Found::DifferentNamesExileWithThis | Found::ExileFaceDown,
            ..
        } | Effect::SearchZones {
            found: Found::ExileWithThis | Found::ExileFaceDown,
            ..
        }
    )
}

/// Whether what is found goes to exile.
const fn exiles(found: Found) -> bool {
    matches!(
        found,
        Found::Exile
            | Found::ExileWithThis
            | Found::DifferentNamesExileWithThis
            | Found::ExileFaceDown
    )
}

/// "Return any number of target creature cards with total power 10 or less from your graveyard":
/// a total the cards share is said before where they are.
fn total_before_graveyard(clause: &str) -> String {
    match clause.split_once(" from your graveyard with total ") {
        Some((cards, total)) => format!("{cards} with total {total} from your graveyard"),
        None => clause.to_owned(),
    }
}
