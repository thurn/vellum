//! The listeners of a [`GameTable`]: each card's triggered abilities under the kind of event they
//! listen to, those that work on the battlefield apart from those that work elsewhere
//! ([`crate::listener::AWAY`]).
//!
//! Implements: none. Indexes each game's triggered abilities by event kind and zone.

use vellum_card::{
    Ability, AbilityIx, AbilityKind, Behavior, CardDef, CounterKind, Effect, Face, FaceIx, Filter,
    GrantIx, LayerSpec, Modification, Objects, Subtype, Types, Words, Zone, ZoneSet,
};

use super::{GameTable, TableError};
use crate::event::{EventKind, Listens};
use crate::ids::CardId;
use crate::listener::{self, Listener};

/// Each card's listeners of one list of a [`GameTable`], one card after another, where each card's
/// start, and for each card the kinds of event they listen to and the zones they work in but the
/// battlefield.
#[derive(Clone, Debug, Default)]
pub(super) struct Indexed {
    pub(super) listeners: Vec<Listener>,
    pub(super) from: Vec<u32>,
    pub(super) kinds: Vec<Listens>,
    pub(super) zones: Vec<ZoneSet>,
    /// Every card's kinds together, once the lists are finished.
    pub(super) all: Listens,
    /// The place of the first granted ability that a counter of each kind of [`GRANTING`] gives
    /// ([`GameTable::counter_grant`]).
    counters: [Option<(usize, FaceIx, GrantIx)>; GRANTING.len()],
}

/// The kinds of counter whose keyword is an ability ([`CounterKind::grants_ability`]).
const GRANTING: [CounterKind; 2] = [CounterKind::Decayed, CounterKind::Exalted];

impl Indexed {
    /// The next card's granted abilities that trigger.
    pub(super) fn push_granted(&mut self, def: &CardDef) {
        let card = self.kinds.len();
        for (kind, found) in GRANTING.into_iter().zip(&mut self.counters) {
            *found = found.or_else(|| {
                def.face_ixs().find_map(|face| {
                    let i = (def.face(face).grants.iter()).position(|a| kind.is_ability(a))?;
                    Some((
                        card,
                        face,
                        GrantIx::new(u8::try_from(i).expect("a grant index")),
                    ))
                })
            });
        }
        self.push(granted(def).iter());
    }

    /// The next card's listeners.
    pub(super) fn push<'a>(&mut self, of: impl Iterator<Item = &'a Listener>) {
        self.from
            .push(u32::try_from(self.listeners.len()).expect("fewer listeners"));
        let (mut kinds, mut zones) = (Listens::NONE, ZoneSet::NONE);
        for l in of {
            kinds |= Listens::event(l.kind);
            zones = zones.union(l.zones.without(ZoneSet::BATTLEFIELD));
            self.listeners.push(*l);
        }
        self.kinds.push(kinds);
        self.zones.push(zones);
    }

    /// Adds to the last card pushed the events that a triggered ability it gives its own spell
    /// listens to, which works on the stack.
    pub(super) fn gives_its_spell(&mut self, kinds: Listens) {
        if kinds != Listens::NONE
            && let (Some(of), Some(zones)) = (self.kinds.last_mut(), self.zones.last_mut())
        {
            *of |= kinds;
            *zones = zones.union(ZoneSet::STACK);
        }
    }

    /// The lists, with the end of the last card's listeners after it.
    pub(super) fn finish(mut self) -> Indexed {
        self.from
            .push(u32::try_from(self.listeners.len()).expect("fewer listeners"));
        self.all = self.kinds.iter().fold(Listens::NONE, |a, &b| a | b);
        self
    }
}

/// The capability for departures from the ordinary block declaration. A single test in
/// combat enables either the deferred banding pass or trigger matching for blocks and for
/// blocking pairs.
pub(super) fn block_declaration_rules(
    capabilities: super::Capabilities,
    listens: Listens,
) -> super::Capabilities {
    use super::{Capabilities, Capability};

    let deferred_banding = Capability::Banding.bit() | Capability::CombatRequirements.bit();
    if capabilities.contains_all(deferred_banding)
        || listens.hears(EventKind::Block)
        || listens.hears(EventKind::Blocked)
    {
        Capability::BlockDeclarationRules.bit()
    } else {
        Capabilities::NONE
    }
}

impl GameTable {
    /// The event kinds any card of this game listens to.
    #[inline]
    pub fn listens_any(&self) -> Listens {
        self.listens_any
    }

    /// The event kinds the triggered abilities of the card at `card` listen to. The crate's
    /// own: others ask [`crate::Copiable::may_listen`], which is nothing for a face-down
    /// permanent whatever its hidden card listens to.
    #[inline]
    pub(crate) fn listens(&self, card: impl CardId) -> Listens {
        self.listens[card.index()]
    }

    /// The triggered abilities of the face `face` of the card at `card` that listen to events of
    /// `kind`, in the order the face lists them: what an event of that kind is matched against, and
    /// nothing else of the face is read. A face-down permanent's face has none (see [CR 708.2a]).
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    #[inline]
    pub fn listeners(
        &self,
        card: impl CardId,
        face: FaceIx,
        kind: EventKind,
    ) -> impl Iterator<Item = &Listener> {
        of_face(&self.listeners, &self.listeners_from, card, face, kind)
    }

    /// The triggered abilities of the face `face` of the card at `card` that listen to events of
    /// `kind` and work in a zone of [`listener::AWAY`], in the order the face lists them: what an
    /// event is matched against for a card in such a zone, which must be one its ability works in
    /// ([`Listener::zones`]).
    #[inline]
    pub fn away_listeners(
        &self,
        card: impl CardId,
        face: FaceIx,
        kind: EventKind,
    ) -> impl Iterator<Item = &Listener> {
        of_face(&self.away_listeners, &self.away_from, card, face, kind)
    }

    /// The zones of [`listener::AWAY`] in which some triggered ability of the card at `card`
    /// works.
    #[inline]
    pub fn works_away(&self, card: impl CardId) -> ZoneSet {
        self.works_away[card.index()]
    }

    /// Every zone of [`listener::AWAY`] in which a triggered ability of some card of the game
    /// works: none in most games, which then never look outside the battlefield.
    #[inline]
    pub fn zones_away(&self) -> ZoneSet {
        self.zones_away
    }

    /// Every kind of event a triggered ability that works outside the battlefield listens to.
    #[inline]
    pub fn listens_away(&self) -> Listens {
        self.listens_away
    }

    /// Every kind of event any triggered ability of the game listens to, wherever it works:
    /// [`GameTable::listens_any`] and [`GameTable::listens_away`], plus events that must be
    /// produced for delayed triggers.
    #[inline]
    pub fn listens_anywhere(&self) -> Listens {
        self.listens_anywhere
    }
}

impl GameTable {
    /// Every kind of event a triggered ability that a card of the game grants other
    /// permanents listens to ([`super::Capability::GrantsTriggers`]): among
    /// [`GameTable::listens_any`] and [`GameTable::listens_away`], and matched apart from the
    /// faces of the battlefield's definitions, from the rows of the table of grants
    /// (`vellum_rules`' `trigger`). They are not among what the layer results say the
    /// battlefield listens to ([`crate::State::listening`]), so that a game with no such card
    /// pays nothing for them as the layers run.
    #[inline]
    pub fn listens_granted(&self) -> Listens {
        self.granted.all
    }

    /// The triggered ability that a counter of `kind`, decayed or exalted, gives its permanent
    /// ([`CounterKind::grants_ability`]), as a card of the game grants it. Every card that puts
    /// such a counter lists it, so a game with one has the ability, and which card's it is
    /// changes nothing: the ability is the same.
    pub fn counter_grant<L: crate::Layout>(
        &self,
        kind: CounterKind,
    ) -> Option<crate::state::GrantRef<L>> {
        let i = GRANTING.iter().position(|&granting| granting == kind)?;
        let (card, face, grant) = self.granted.counters[i]?;
        let card = CardId::from_index(card);
        Some(crate::state::GrantRef::on_face(self, card, face, grant))
    }

    /// The triggered ability at `grant` among the grants across all faces of the card at
    /// `card`, if a continuous effect grants it and the engine matches it as a granted one
    /// ([`listener::granted_kind`]): its trigger and the kind of event it listens to. The
    /// listener's [`Listener::ability`] is the index of the grant.
    #[inline]
    pub fn granted_trigger(&self, card: impl CardId, grant: GrantIx) -> Option<&Listener> {
        let offset =
            |i: usize| usize::try_from(self.granted.from[i]).expect("a listener offset fits");
        self.granted.listeners[offset(card.index())..offset(card.index() + 1)]
            .iter()
            .find(|l| l.ability.index() == grant.index())
    }
}

/// Listeners use the same card-wide grant index as the rows in the layers.
fn granted(def: &CardDef) -> Vec<Listener> {
    let mut listeners = Vec::new();
    let mut offset = 0;
    for face in def.face_ixs() {
        let printed = def.face(face);
        for (i, ability) in printed.grants.iter().enumerate() {
            if super::capability::granted_trigger(printed, i)
                && let Some(kind) = listener::granted_kind(ability)
                && let Some(trigger) = ability.trigger()
            {
                listeners.push(Listener {
                    kind,
                    face,
                    ability: AbilityIx::new(u8::try_from(offset + i).expect("a grant index")),
                    trigger,
                    zones: ability.zones(),
                });
            }
        }
        offset += printed.grants.len();
    }
    listeners
}

/// The listeners of `face` of the card at `card` that listen to `kind`, from one list of a
/// [`GameTable`] and the index of where each card's start in it ([`Indexed`]).
#[inline]
fn of_face<'a>(
    listeners: &'a [Listener],
    from: &[u32],
    card: impl CardId,
    face: FaceIx,
    kind: EventKind,
) -> impl Iterator<Item = &'a Listener> {
    let offset = |i: usize| usize::try_from(from[i]).expect("a listener offset fits in usize");
    listeners[offset(card.index())..offset(card.index() + 1)]
        .iter()
        .filter(move |l| l.kind == kind && l.face == face)
}

/// Whether the engine finds each ability of `def`, and each it grants, wherever it says it
/// works ([`listener::found_where_it_works`]), and reads each it grants
/// ([`listener::read_when_granted`]) or gives a copy ([`listener::kept_with_grants`]).
pub(super) fn found_where_they_work(def: &CardDef) -> Result<(), TableError> {
    let card = def.name;
    let mut faces = def.faces.iter();
    let mut abilities = faces
        .clone()
        .flat_map(|f| f.abilities.iter().chain(f.grants));
    if !abilities.all(listener::found_where_it_works) {
        return Err(TableError::Zone { card });
    }
    // A triggered ability a copy exception gives is matched from the copy's copiable values
    // (`listener::given`), not from what a continuous effect grants. The layers keep the other
    // kinds that they can with the permanent's grants, and any other would do nothing.
    let given_and_read = |f: &Face, i: usize| {
        let ability = &f.grants[i];
        !listener::given_by_exception(f, i)
            || ability.kind() == AbilityKind::Triggered
            || listener::kept_with_grants(ability)
    };
    let read = |f: &Face| {
        (0..f.grants.len()).all(|i| {
            let ability = &f.grants[i];
            (listener::read_when_granted(ability)
                && (!super::is_granted_with_mana_price(ability) || granted_to_itself(f, i))
                && (!super::is_granted_with_life_price(ability)
                    || granted_to_lands(f, i)
                    || granted_to_itself(f, i)))
                || ((ability.kind() == AbilityKind::Triggered
                    || listener::changes_ability_costs(ability)
                    || listener::exempts_legend_rule(ability)
                    || listener::enters_with_fixed_counters(ability)
                    || ability.commander_keyword_of().is_some())
                    && listener::given_by_exception(f, i))
                || given_to_cards(f, i)
                || given_to_entering_spell(f, i)
                || listener::given_in_exile(f, i)
                || crate::elsewhere::given_to_its_spell(f, i)
                || crate::elsewhere::given_to_spells(f, i)
        })
    };
    if def.faces.iter().map(|f| f.grants.len()).sum::<usize>() > 128
        || !faces.all(|f| {
            read(f)
                && (0..f.grants.len())
                    .all(|i| given_and_read(f, i) && !gives_a_hand_ability_elsewhere(f, i))
        })
    {
        return Err(TableError::Granted { card });
    }
    Ok(())
}

/// Whether an effect of `face` gives a permanent spell on the stack the entering replacement
/// ability `grant` ([`vellum_card::KeywordEffect::GrantSpellAbility`]), which applies as the
/// permanent enters (see CR 400.7a).
fn given_to_entering_spell(face: &Face, grant: usize) -> bool {
    face.grants[grant]
        .replacement()
        .is_some_and(|r| r.replaces == vellum_card::Replaced::ThisEnters)
        && (face.abilities.iter().chain(face.grants)).any(|giver| {
            matches!(giver.body(), Behavior::Data(effect) if effect.any(&|effect| {
                matches!(
                    effect,
                    Effect::Keyword(vellum_card::KeywordEffect::GrantSpellAbility(given))
                        if given.grant.index() == grant
                )
            }))
        })
}

/// Whether `face` gives the granted ability `grant` to cards in a graveyard or a hand
/// ([`Effect::GrantCardAbility`], [`Modification::GrantToCards`]), and it is one that the activations of those zones offer
/// ([`crate::State::card_grant`]).
fn given_to_cards(face: &Face, grant: usize) -> bool {
    let ability = &face.grants[grant];
    ability.kind() == AbilityKind::Activated
        && (ability.zones() == vellum_card::ZoneSet::GRAVEYARD
            || ability.zones() == vellum_card::ZoneSet::HAND)
        && (face.abilities.iter()).any(|giver| {
            if let Some(layer) = giver.layer() {
                return (layer.modifications.iter()).any(
                    |m| matches!(m, Modification::GrantToCards(given) if given.index() == grant),
                );
            }
            let Behavior::Data(effect) = giver.body() else {
                return false;
            };
            effect.any(&|effect| {
                matches!(effect, Effect::GrantCardAbility(given) if given.grant.index() == grant)
            })
        })
}

/// Whether a static ability of `face` gives the granted ability `grant`, which works only in a hand,
/// to cards that need not be in one ([`Modification::GrantToCards`]). The ability would do nothing
/// elsewhere, and the layers count the cards with cycling in a graveyard by what the cards print
/// ([`crate::static_ability::reads_printed`]), so they would miss a card given cycling there.
fn gives_a_hand_ability_elsewhere(face: &Face, grant: usize) -> bool {
    face.grants[grant].zones() == ZoneSet::HAND
        && (face.abilities.iter().filter_map(Ability::layer)).any(|layer| {
            (layer.modifications.iter())
                .any(|m| matches!(m, Modification::GrantToCards(given) if given.index() == grant))
                && !matches!(layer.affected, Objects::Everywhere(filter) if in_a_hand(filter))
        })
}

/// Whether `filter` is, or is a list that has, [`Filter::InZone`] of a hand.
fn in_a_hand(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().any(|&filter| in_a_hand(filter))
    } else {
        matches!(filter, Filter::InZone(Zone::Hand))
    }
}

/// Whether every continuous effect of `face` that grants its ability at `grant` grants it to the
/// permanent itself, and `face` has no mana ability that sacrifices it. The mana solver's
/// planned sequences use a permanent once, so they would miss a payment that taps one for a
/// granted ability with a mana price and then sacrifices it for its own mana, as a creature
/// with "Sacrifice this creature: Add {C}." could. Such a grant is refused instead.
fn granted_to_itself(face: &Face, grant: usize) -> bool {
    !face.abilities.iter().any(super::is_consumed)
        && granting(face, grant).all(|layer| layer.affected == Objects::This)
}

/// Whether every continuous effect of `face` that grants its ability at `grant` grants it to
/// lands alone, as "Other Caves you control have "{T}, Pay 1 life: Add one mana of any color.""
/// does. The payment that [`granted_to_itself`] keeps out needs a permanent that sacrifices
/// itself for mana without {T}, and lands that do so for mana also tap, so a land uses only one
/// of its mana abilities. A land that sacrifices itself for another effect is no such permanent.
/// "Enchanted land has ..." is of a land too: the target of the Aura's spell says what it enchants,
/// and an Aura on a permanent that is no longer a land is put into its owner's graveyard (see
/// CR 704.5m).
fn granted_to_lands(face: &Face, grant: usize) -> bool {
    granting(face, grant).all(|layer| {
        if layer.affected == Objects::AttachedTo {
            return enchants_lands_alone(face);
        }
        let affected = if let Objects::Other(others) = layer.affected {
            others
        } else {
            &layer.affected
        };
        matches!(affected, Objects::All { filter, .. } if lands_alone(filter))
    })
}

/// Whether `face` is an Aura that enchants lands alone, as "Enchant land" says. An Equipment has no
/// spell ability with a target, so it is none.
fn enchants_lands_alone(face: &Face) -> bool {
    face.subtypes.read(&Words::NONE).contains(Subtype::Aura)
        && (face.abilities.iter())
            .filter(|ability| ability.kind() == AbilityKind::Spell)
            .any(|ability| matches!(ability.targets(), [spec] if lands_alone(&spec.filter)))
}

/// Whether everything `filter` accepts is a land, because it says so outright or names a land
/// type (see [CR 205.3i]): "Lands have their own unique set of subtypes; these subtypes are called
/// land types."
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
fn lands_alone(filter: &Filter) -> bool {
    if let Filter::All(all) = filter {
        return all.iter().any(lands_alone);
    }
    matches!(filter, Filter::Types(Types::LAND))
        || matches!(filter, Filter::SubtypeWord(word) if word.printed().card_type() == Types::LAND)
}

/// The continuous effects of `face`'s static abilities that grant its ability at `grant`.
fn granting(face: &Face, grant: usize) -> impl Iterator<Item = &'static LayerSpec> {
    (face.abilities.iter())
        .filter_map(vellum_card::Ability::layer)
        .filter(move |layer| {
            (layer.modifications.iter())
                .any(|m| matches!(m, Modification::Grant(ix) if ix.index() == grant))
        })
}
