//! The copy exceptions of a [`super::Permanent`]'s copiable values.

use serde::{Deserialize, Serialize};
use vellum_engine::additions::{Addition, DefinedStat};
use vellum_engine::card::{Colors, ExceptIx};
use vellum_engine::layout::Layout;
use vellum_engine::state::State;
use vellum_engine::{CardId as _, GameTable};

use super::face::Face;
use super::{game_index, is_default};

/// A copy exception: the one at `except` among the copy exceptions of the face `face` of the
/// card named `card`, or, with no `except`, every ability of that face, as a card under a
/// merged permanent gives it (CR 731.2a). A checkpoint keeps the permanent's values and not
/// the cards under it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exception {
    pub card: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub face: Face,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub except: Option<u8>,
    /// What a token's creator defined of it, in place of an exception a card lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defined: Option<Defined>,
}

/// A power or toughness that the effect creating a token defined, the color and the creature
/// type it chose, or what a word of it read as after a text change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Defined {
    Power(i64),
    Toughness(i64),
    /// The color by its place among the five, and the type by its name, or none for one that no
    /// card of the game names.
    #[serde(rename_all = "camelCase")]
    Chosen {
        color: u8,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        creature_type: Option<String>,
    },
    /// The colors that its creator's changed color words read as, by their places among the five.
    ReadColors(Vec<u8>),
    /// The subtype that a changed word of what made it read as, by its name, or none for one that no
    /// card of the game names.
    ReadSubtype(Option<String>),
}

impl Defined {
    /// What `addition` says a token's creator defined, if it is that.
    fn of<C: vellum_engine::CardId>(t: &GameTable, addition: Addition<C>) -> Option<Defined> {
        if let Some((stat, value)) = addition.defined_value() {
            return Some(match stat {
                DefinedStat::Power => Defined::Power(value),
                DefinedStat::Toughness => Defined::Toughness(value),
            });
        }
        if let Some(colors) = addition.colors_read() {
            let places = (0..).zip(Colors::EACH);
            let read = places.filter_map(|(n, color)| colors.contains(color).then_some(n));
            return Some(Defined::ReadColors(read.collect()));
        }
        if let Some(number) = addition.subtype_read() {
            let subtype = number.and_then(|n| t.subtypes().subtype(n));
            return Some(Defined::ReadSubtype(
                subtype.map(|subtype| subtype.name().to_owned()),
            ));
        }
        let (chosen, creature_type) = addition.chosen_qualities()?;
        let (color, _) = (0..).zip(Colors::EACH).find(|&(_, c)| c == chosen)?;
        let creature_type = creature_type
            .and_then(|n| t.subtypes().subtype(n))
            .map(|subtype| subtype.name().to_owned());
        Some(Defined::Chosen {
            color,
            creature_type,
        })
    }

    /// The addition it is in the game of table `t`.
    fn addition<C: vellum_engine::CardId>(&self, t: &GameTable) -> Result<Addition<C>, String> {
        Ok(match self {
            &Defined::Power(value) => Addition::defined(DefinedStat::Power, value)
                .map_err(|_| format!("defined power {value} is past the layout"))?,
            &Defined::Toughness(value) => Addition::defined(DefinedStat::Toughness, value)
                .map_err(|_| format!("defined toughness {value} is past the layout"))?,
            Defined::Chosen {
                color,
                creature_type,
            } => {
                let color = *(Colors::EACH.get(usize::from(*color)))
                    .ok_or_else(|| format!("no color is numbered {color}"))?;
                let creature_type = match creature_type {
                    Some(name) => Some(
                        (t.subtypes().creature_types())
                            .find_map(|(n, subtype)| (subtype.name() == name).then_some(n))
                            .ok_or_else(|| format!("no card of the game is a {name}"))?,
                    ),
                    None => None,
                };
                Addition::chosen(color, creature_type)
            }
            Defined::ReadColors(places) => {
                let mut colors = Colors::NONE;
                for &place in places {
                    let color = *(Colors::EACH.get(usize::from(place)))
                        .ok_or_else(|| format!("no color is numbered {place}"))?;
                    colors = colors.union(color);
                }
                Addition::read_colors(colors)
            }
            Defined::ReadSubtype(None) => Addition::read_subtype(None),
            Defined::ReadSubtype(Some(name)) => Addition::read_subtype(Some(
                (0..=u8::MAX)
                    .find(|&n| (t.subtypes().subtype(n)).is_some_and(|s| s.name() == name))
                    .ok_or_else(|| format!("no card of the game names {name}"))?,
            )),
        })
    }
}

impl Exception {
    /// The exceptions of the copiable values of the object in `slot`.
    pub(crate) fn of<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> Vec<Exception> {
        s.copiable(slot)
            .additions()
            // Only a spell on the stack lacks epic, and no spell is rebuilt from these. No game is
            // rebuilt with a token that keeps changed words (`Checkpoint::lingering`).
            .filter(|a| !a.is_without_epic() && a.words_read().is_none())
            .map(|a| match Defined::of(t, a) {
                // It names no card.
                Some(defined) => Exception {
                    card: String::new(),
                    face: Face::default(),
                    except: None,
                    defined: Some(defined),
                },
                None => Exception {
                    card: t.def(a.card()).name.to_owned(),
                    face: Face::of(a.face()),
                    except: a.except().map(ExceptIx::get),
                    defined: None,
                },
            })
            .collect()
    }

    /// The addition this names in the game of table `t`.
    pub(super) fn addition<C: vellum_engine::CardId>(
        &self,
        t: &GameTable,
    ) -> Result<Addition<C>, String> {
        if let Some(defined) = &self.defined {
            return defined.addition(t);
        }
        let ix = game_index(t, &self.card)?;
        let face = self.face.ix();
        let lists = t.def(ix).faces.get(usize::from(face.get()));
        let card = ix
            .to::<C>()
            .ok_or_else(|| format!("the game has no {}", self.card))?;
        let Some(except) = self.except else {
            return Ok(Addition::every_ability(card, face));
        };
        if lists.is_none_or(|f| usize::from(except) >= f.excepts.len()) {
            return Err(format!("{} lists no copy exception {except}", self.card));
        }
        Ok(Addition::new(card, face, ExceptIx::new(except)))
    }
}
