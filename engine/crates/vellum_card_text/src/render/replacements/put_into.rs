//! "If [objects] would be put into [zone] from anywhere, [instead]."

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use super::super::words::with_article;
use super::replacement_destination;
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "If [objects] would be put into [zone] from anywhere and it wasn't cycled, [instead]."
    pub(in crate::render) fn replaced_put_into_not_cycled(
        &mut self,
        objects: Filter,
        zone: Zone,
        instead: Zone,
    ) -> String {
        self.replaced_put_into(objects, zone, instead, None)
            .replacen(" from anywhere,", " from anywhere and it wasn't cycled,", 1)
    }

    /// "If a card would be put into enchanted player's graveyard from anywhere, instead that card
    /// is revealed and put on the bottom of that player's library" (Wheel of Sun and Moon).
    pub(in crate::render) fn put_on_bottom_instead(
        &mut self,
        objects: Filter,
        zone: Zone,
    ) -> String {
        let (whose, library) = match objects {
            Filter::All(&[Filter::Owned(&owner), Filter::Not(&Filter::Token)]) => {
                let whose = self.possessive(owner);
                let library = if owner == Players::You {
                    "your"
                } else {
                    "that player's"
                };
                (Some(whose), library)
            }
            _ => (None, "its owner's"),
        };
        let (what, place) = if let Some(whose) = whose {
            ("a card".to_owned(), format!("{whose} {}", zone_name(zone)))
        } else {
            let kind = Kind::Card(None);
            let what = with_article(&self.noun(objects, kind).singular(kind));
            (what, with_article(zone_name(zone)))
        };
        format!(
            "if {what} would be put into {place} from anywhere, instead that card is revealed and \
             put on the bottom of {library} library"
        )
    }

    /// "If [objects] would be put into [zone] from anywhere, [instead]."
    pub(in crate::render) fn replaced_put_into(
        &mut self,
        objects: Filter,
        zone: Zone,
        instead: Zone,
        counter: Option<(CounterKind, u8)>,
    ) -> String {
        // "If a nontoken creature an opponent owns would die or a creature card not on the
        // battlefield would be put into an opponent's graveyard, exile that card instead"
        // (Anafenza, the Foremost).
        if is_opponents_nontoken_creature_exiled(objects, zone, instead, counter) {
            return "if a nontoken creature an opponent owns would die or a creature card not on \
                    the battlefield would be put into an opponent's graveyard, exile that card \
                    instead"
                .to_owned();
        }
        // A card (not a token) owned by an opponent is put into "an opponent's graveyard", as the Leylines say.
        let opponents_graveyard = zone == Zone::Graveyard && is_opponents_card(objects);
        // "If a card you didn't control would be put into an opponent's graveyard" (Valgavoth,
        // Terror Eater).
        let not_controlled = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::All(&[
                    Filter::Owned(&Players::EachOpponent),
                    Filter::Not(&Filter::Token),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])
            );
        // "If a card or token would be put into your graveyard from anywhere": a graveyard holds
        // what its player owns, so the owner says whose it is (Hades, Sorcerer of Eld).
        let your_graveyard = zone == Zone::Graveyard && objects == Filter::Owned(&Players::You);
        // "If a card would be put into your graveyard from anywhere": a card, so not a token.
        let your_card = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::All(
                    &[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]
                        | &[Filter::Not(&Filter::Token), Filter::Owned(&Players::You)]
                )
            );
        // "If a card that has a cycling ability would be put into your graveyard from anywhere"
        // (Abandoned Sarcophagus).
        let your_cycler = zone == Zone::Graveyard
            && matches!(
                objects,
                Filter::All(&[
                    Filter::Owned(&Players::You),
                    Filter::Not(&Filter::Token),
                    Filter::HasCycling,
                ])
            );
        // "If a permanent would be put into a graveyard, exile it instead": the filter is the
        // battlefield, so the move is from there and Oracle text does not say "from anywhere"
        // (Samurai of the Pale Curtain).
        if counter.is_none()
            && let Some(clause) = self.battlefield_put_into(objects, zone, instead)
        {
            return clause;
        }
        let from_battlefield = objects == Filter::InZone(Zone::Battlefield);
        // The face's own move: "If Luminous Phantom would be put into a graveyard from anywhere,
        // exile it instead." Its filter is its own name, which Oracle says as the card's name.
        let this_card = matches!(objects, Filter::Named(name) if name == self.name);
        let what = if from_battlefield {
            "a permanent".to_owned()
        } else if this_card {
            self.this.clone()
        } else if objects == Filter::Any || your_graveyard {
            "a card or token".to_owned()
        } else if opponents_graveyard || your_card {
            "a card".to_owned()
        } else if your_cycler {
            "a card that has a cycling ability".to_owned()
        } else if not_controlled {
            "a card you didn't control".to_owned()
        } else {
            let kind = Kind::Card(None);
            with_article(&self.noun(objects, kind).singular(kind))
        };
        let place = match zone {
            Zone::Graveyard if opponents_graveyard || not_controlled => {
                "an opponent's graveyard".to_owned()
            }
            Zone::Graveyard if your_graveyard || your_card || your_cycler => {
                "your graveyard".to_owned()
            }
            Zone::Exile => "exile".to_owned(),
            zone @ (Zone::Library
            | Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command) => with_article(zone_name(zone)),
        };
        let instead = match (instead, counter) {
            (Zone::Exile, Some((kind, count))) => {
                let counter = super::super::arrival::render_counters(kind, count);
                format!("instead exile it with {counter} on it")
            }
            (zone, _) => replacement_destination(zone),
        };
        let from = if from_battlefield {
            ""
        } else {
            " from anywhere"
        };
        format!("if {what} would be put into {place}{from}, {instead}")
    }
}

fn is_opponents_card(objects: Filter) -> bool {
    matches!(
        objects,
        Filter::Owned(&Players::EachOpponent)
            | Filter::All(
                &[
                    Filter::Owned(&Players::EachOpponent),
                    Filter::Not(&Filter::Token)
                ] | &[
                    Filter::Not(&Filter::Token),
                    Filter::Owned(&Players::EachOpponent)
                ]
            )
    )
}

fn is_opponents_nontoken_creature_exiled(
    objects: Filter,
    zone: Zone,
    instead: Zone,
    counter: Option<(CounterKind, u8)>,
) -> bool {
    zone == Zone::Graveyard
        && instead == Zone::Exile
        && counter.is_none()
        && matches!(
            objects,
            Filter::All(&[
                Filter::Types(crate::Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Owned(&Players::EachOpponent),
            ])
        )
}
