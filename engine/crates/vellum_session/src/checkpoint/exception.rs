//! The copy exceptions of a [`super::Permanent`]'s copiable values.

use serde::{Deserialize, Serialize};
use vellum_engine::additions::{Addition, DefinedStat};
use vellum_engine::card::ExceptIx;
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
    /// A token's defined power or toughness, in place of an exception a card lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defined: Option<Defined>,
}

/// A power or toughness that the effect creating a token defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Defined {
    Power(i8),
    Toughness(i8),
}

impl Exception {
    /// The exceptions of the copiable values of the object in `slot`.
    pub(crate) fn of<L: Layout>(t: &GameTable, s: &State<L>, slot: L::Slot) -> Vec<Exception> {
        s.copiable(slot)
            .additions()
            // Only a spell on the stack lacks epic, and no spell is rebuilt from these.
            .filter(|a| !a.is_without_epic())
            .map(|a| match a.defined_value() {
                // It names no card.
                Some((stat, value)) => Exception {
                    card: String::new(),
                    face: Face::default(),
                    except: None,
                    defined: Some(match stat {
                        DefinedStat::Power => Defined::Power(value),
                        DefinedStat::Toughness => Defined::Toughness(value),
                    }),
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
        if let Some(defined) = self.defined {
            let (stat, value) = match defined {
                Defined::Power(value) => (DefinedStat::Power, value),
                Defined::Toughness(value) => (DefinedStat::Toughness, value),
            };
            return Ok(Addition::defined(stat, i64::from(value)));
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
