//! The browsers that show one zone at a time behind a tab for each: a target choice spanning
//! both players' graveyards, and a choice of cards from two zones of one player, as Doomsday's
//! search of its caster's library and graveyard.

use vellum_card::Subtype;
use vellum_card_text::{render_card_filter, render_optional_card_filter};
use vellum_engine::Layout;
use vellum_engine::sorting;
use vellum_engine::state::Pending;
use vellum_messages::Msg;

use super::super::held::{Clicked, Table, labelled};
use super::super::wording::zone_tab;
use super::super::{ButtonId, Lies, PromptView};
use super::{ObjectId, Side, Subject, ZoneName, card};

/// What the browser is for, which says its words.
#[derive(Clone, Debug)]
enum Kind {
    /// A target or another choice in either graveyard: a target's subtitle is the instruction
    /// its filter gives.
    Graveyards { title: Msg, subtitle: Msg },
    /// Cards from two or more zones of the player who chooses.
    Zones,
}

#[derive(Clone, Debug)]
pub(super) struct Tabs {
    kind: Kind,
    /// The tab shown, an index into `piles`.
    active: usize,
    /// Each tab's zone and the cards it shows, in the order the tabs are listed.
    piles: Vec<(Lies, Vec<ObjectId>)>,
}

impl Tabs {
    /// The browser of targets in both graveyards, where `eligible` has cards in each and
    /// nowhere else.
    pub(super) fn graveyards<L: Layout>(
        table: &Table<'_, L>,
        eligible: &[ObjectId],
    ) -> Option<Self> {
        let words = (Msg::prompt_graveyard_target_title(), instruction(table));
        Self::both_graveyards(table, eligible, words)
    }

    /// [`Tabs::graveyards`] for a choice that is no target, with its title and subtitle: the
    /// creature card Superior Spider-Man enters as a copy of.
    pub(super) fn both_graveyards<L: Layout>(
        table: &Table<'_, L>,
        eligible: &[ObjectId],
        (title, subtitle): (Msg, Msg),
    ) -> Option<Self> {
        let players = &table.view.players;
        let piles = [
            &players.you().graveyard,
            &players.at(Side::OPPONENT).graveyard,
        ];
        if piles
            .iter()
            .any(|pile| !eligible.iter().any(|slot| pile.contains(slot)))
            || !eligible
                .iter()
                .all(|slot| piles.iter().any(|pile| pile.contains(slot)))
        {
            return None;
        }
        let lies = |player| Lies {
            player,
            zone: ZoneName::Graveyard,
        };
        Some(Self {
            kind: Kind::Graveyards { title, subtitle },
            // Arena opens the far graveyard first (WQiYBv23buw 35:54.3, 2VW6ZzmS8U4 6:13.7).
            active: 1,
            piles: vec![
                (lies(Side::YOU), piles[0].clone()),
                (lies(Side::OPPONENT), piles[1].clone()),
            ],
        })
    }

    /// The browser of `tray`, the cards a choice can take in the order it lays them out,
    /// where they lie in two or more zones that each have a tab's words: Arena's "Choose
    /// Cards", with "Your Library" and "Your Graveyard" at its left (`XQi0k3X_Zu0 4:39.0`).
    /// The library's tab comes first and opens shown.
    pub(super) fn zones<L: Layout>(table: &Table<'_, L>, tray: &[ObjectId]) -> Option<Self> {
        const ORDER: [ZoneName; 4] = [
            ZoneName::Library,
            ZoneName::Graveyard,
            ZoneName::Hand,
            ZoneName::Exile,
        ];
        let mut piles: Vec<(Lies, Vec<ObjectId>)> = Vec::new();
        for &slot in tray {
            let object = table.object(slot)?;
            let lies = Lies {
                player: object.owner,
                zone: object.zone,
            };
            zone_tab(lies, 0)?;
            match piles.iter_mut().find(|(at, _)| *at == lies) {
                Some((_, cards)) => cards.push(slot),
                None => piles.push((lies, vec![slot])),
            }
        }
        if piles.len() < 2 {
            return None;
        }
        let rank = |lies: &Lies| {
            let zone = ORDER.iter().position(|&z| z == lies.zone);
            (lies.player != Side::YOU, zone)
        };
        sorting::by_key(&mut piles, |(lies, _)| rank(lies));
        Some(Self {
            kind: Kind::Zones,
            active: 0,
            piles,
        })
    }

    pub(super) fn cards(&self) -> &[ObjectId] {
        &self.piles[self.active].1
    }

    pub(super) fn shows(&self, on: Subject) -> bool {
        self.cards().iter().any(|&slot| card(slot) == on)
    }

    /// Whether a pick may be made only among the cards of the tab shown: a target, which
    /// Arena takes from the graveyard on view. Cards chosen from several zones are kept
    /// across tabs.
    pub(super) fn picks_shown_only(&self) -> bool {
        matches!(self.kind, Kind::Graveyards { .. })
    }

    /// The words the prompt confirms with, where the browser has its own: "Done" under
    /// "Choose Cards", with the count of the `picked` cards across every zone over the `most`
    /// the choice takes (UI Conventions, exception 13), so that picks in a zone not shown
    /// are counted.
    pub(super) fn confirm(&self, picked: usize, most: u16) -> Option<Msg> {
        match self.kind {
            Kind::Graveyards { .. } => None,
            Kind::Zones => Some(Msg::prompt_zones_browser_counted(
                i64::try_from(picked).unwrap_or(i64::MAX),
                i64::from(most),
            )),
        }
    }

    pub(super) fn switch(&mut self, to: Lies) -> Clicked {
        let Some(at) = self.piles.iter().position(|(lies, _)| *lies == to) else {
            return Clicked::Same;
        };
        if self.active == at {
            return Clicked::Same;
        }
        self.active = at;
        Clicked::Changed
    }

    /// Puts the browser's title, the zone shown and a button for each tab on `view`. A tab of
    /// a choice of cards from several zones counts the cards of `picked` in its zone; a
    /// target's tab, which Arena picks from only while it is shown, counts none.
    pub(super) fn show(&self, view: &mut PromptView, picked: &[Subject]) {
        view.from = Some(self.piles[self.active].0);
        match &self.kind {
            Kind::Graveyards { title, subtitle } => {
                view.title = title.clone();
                // Its disabled Submit 0 is the target pick's own (`Objects::buttons`).
                view.subtitle = subtitle.clone();
            }
            Kind::Zones => {
                view.title = Msg::prompt_zones_browser_title();
                view.subtitle = Msg::prompt_zones_browser_subtitle();
            }
        }
        for (lies, cards) in &self.piles {
            let lies = *lies;
            let count = match self.kind {
                Kind::Graveyards { .. } => 0,
                Kind::Zones => (cards.iter())
                    .filter(|&&slot| picked.contains(&card(slot)))
                    .count(),
            };
            let label = zone_tab(lies, count).unwrap_or_default();
            view.buttons.push(labelled(
                ButtonId::ShowZone {
                    player: lies.player,
                    zone: lies.zone,
                },
                label,
                true,
                false,
            ));
        }
    }
}

/// The target's filter supplies the instruction, including any current text changes. A target
/// that may be left out is "up to one", as in the pick of a permanent or a player. It is empty
/// where the prompt has no filter to say.
fn instruction<L: Layout>(table: &Table<'_, L>) -> Msg {
    (|| {
        let Pending::Casting(casting) = *table.shown.pending() else {
            return None;
        };
        let entry = table.shown.stack().last()?;
        let ability = entry.ability_in(table.t)?;
        let spec = match ability.targets_or_modes() {
            Ok(specs) => specs.get(casting.spec.index())?,
            Err(modal) => {
                let picks = table.shown.entry_modes(entry);
                let (mode, spec) = modal.target(picks, casting.spec)?;
                mode.targets.get(spec.index())?
            }
        };
        let words = table.shown.entry_words(entry);
        let face = table.t.def(entry.card()).face(entry.face());
        let aura = entry.spell().is_some() && face.subtypes.read(&words).contains(Subtype::Aura);
        Some(if spec.optional && !spec.several() {
            Msg::prompt_target_up_to_one(render_optional_card_filter(spec.filter, &words))
        } else if aura {
            Msg::prompt_graveyard_target_aura(render_card_filter(spec.filter, &words))
        } else {
            Msg::prompt_graveyard_target_subtitle(render_card_filter(spec.filter, &words))
        })
    })()
    .unwrap_or_default()
}
