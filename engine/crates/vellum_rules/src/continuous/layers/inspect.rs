//! Inspection of the changes made by the layer calculation.
//!
//! Implements: none. Observes the parent module's calculation without changing the game.

use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Layer};
use crate::definition::Definition;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Affects, Derived, Flag, LayerChange, Payload, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::derive::Rederive;

use super::{Apply, position, recompute};

/// Layers 1 and 3 are applied separately from the sorted list of effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppliedLayer {
    Copiable,
    Text,
    Effect(Layer),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source<L: Layout> {
    Card {
        card: L::Card,
        permanent: Option<L::Slot>,
    },
    Counters,
    FaceDown,
    Designation,
}

/// The characteristics that actually changed, including changes later overwritten.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Characteristic {
    Name,
    ManaCost,
    Types,
    Supertypes,
    Subtypes,
    Colors,
    Controller,
    Keywords,
    Protection,
    Abilities,
    Power,
    Toughness,
    Text,
    Loyalty,
    Defense,
}

#[derive(Debug)]
pub struct Change<L: Layout> {
    pub layer: AppliedLayer,
    pub source: Source<L>,
    pub changed: Vec<Characteristic>,
    pub after: Derived<L>,
}

#[derive(Debug)]
pub struct LayerReport<L: Layout> {
    pub printed_face: FaceIx,
    pub printed: Derived<L>,
    pub current: Derived<L>,
    pub changes: Vec<Change<L>>,
}

pub(super) enum Stage<'a, L: Layout> {
    Base,
    Designation,
    Text,
    Effect(&'a Apply<L>),
    Counters,
}

/// The empty implementation lets the compiler discard observation in ordinary games.
pub(super) trait Trace<L: Layout> {
    fn record(&mut self, _: &Rederive<'_, L>, _: Stage<'_, L>) {}

    /// Observe membership before the change applies, even if no characteristic changes.
    fn selected(&mut self, _: LayerChange<L>, _: Bitboard<L::Slot>) {}
}
impl<L: Layout> Trace<L> for () {}

struct Watch<'a, L: Layout> {
    table: &'a GameTable,
    slot: L::Slot,
    at: usize,
    report: LayerReport<L>,
}

/// Reports the printed values and every change in application order. [CR 613.1]:
/// "The values of an object's characteristics are determined by starting with the
/// actual object. For a card, that means the values of the characteristics printed
/// on that card." The copy runs the real calculation, including dependency order.
/// Only the final pass after grants have settled contributes to the explanation.
///
/// [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131
#[allow(
    clippy::disallowed_methods,
    reason = "inspection compares the actual printed face with its layer results"
)]
pub fn object_layers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<LayerReport<L>, Full> {
    let object = s.object(slot);
    let card = s.card_really_is(slot);
    let printed_face = if object.flags().has(Flag::Copy) || object.face().is_face_down() {
        FaceIx::FRONT
    } else {
        object.face()
    };
    let definition = Definition::<L>::of_face(card, printed_face);
    let face = definition.face(t);
    let at = s.battlefield_position(slot);
    let printed = Derived {
        power: L::Pt::from(face.power.unwrap_or(0)),
        toughness: L::Pt::from(face.toughness.unwrap_or(0)),
        types: face.types,
        supertypes: face.supertypes,
        colors: face.colors,
        controller: at.map_or_else(
            || s.controller_or_owner(slot).unwrap_or_default(),
            |i| s.base_controller_at(i),
        ),
        keywords: face.keywords,
        subtypes: definition.subtypes(t),
        ..Derived::default()
    };
    let mut report = LayerReport {
        printed_face,
        printed,
        current: printed,
        changes: Vec::new(),
    };
    if let Some(at) = at {
        let mut copy = s.clone();
        copy.forget_derived();
        let mut watch = Watch {
            table: t,
            slot,
            at,
            report,
        };
        recompute(&mut copy, t, &mut 0, &mut watch)?;
        Ok(watch.report)
    } else {
        report.elsewhere(s, t, slot);
        Ok(report)
    }
}

impl<L: Layout> LayerReport<L> {
    fn push(
        &mut self,
        layer: AppliedLayer,
        source: Source<L>,
        after: Derived<L>,
        mut changed: Vec<Characteristic>,
    ) {
        use Characteristic as C;
        let before = self.current;
        for (different, field) in [
            ({ before.types } != { after.types }, C::Types),
            ({ before.supertypes } != { after.supertypes }, C::Supertypes),
            ({ before.subtypes } != { after.subtypes }, C::Subtypes),
            ({ before.colors } != { after.colors }, C::Colors),
            ({ before.controller } != { after.controller }, C::Controller),
            ({ before.keywords } != { after.keywords }, C::Keywords),
            ({ before.protection } != { after.protection }, C::Protection),
            (
                { before.granted } != { after.granted } || { before.lost } != { after.lost },
                C::Abilities,
            ),
            ({ before.power } != { after.power }, C::Power),
            ({ before.toughness } != { after.toughness }, C::Toughness),
        ] {
            if different && !changed.contains(&field) {
                changed.push(field);
            }
        }
        if !changed.is_empty() {
            self.changes.push(Change {
                layer,
                source,
                changed,
                after,
            });
        }
        self.current = after;
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "compares printed and copiable faces before layer effects"
    )]
    fn base(&mut self, s: &State<L>, t: &GameTable, slot: L::Slot, after: Derived<L>) {
        self.changes.clear();
        self.current = self.printed;
        let def = t.def(s.card_really_is(slot));
        let printed = def.face(self.printed_face);
        let values = s.copiable(slot);
        let face = values.face(t);
        let mut changed = Vec::new();
        if def.face_name(self.printed_face) != values.name(t) {
            changed.push(Characteristic::Name);
        }
        if printed.has_mana_cost.then_some(printed.cost)
            != (face.has_mana_cost && !values.lacks_mana_cost(t)).then(|| values.mana_cost(t))
        {
            changed.push(Characteristic::ManaCost);
        }
        if !std::ptr::eq(printed.abilities, face.abilities)
            || !values.other_half_abilities(t).is_empty()
        {
            changed.push(Characteristic::Abilities);
        }
        if (printed.loyalty, printed.loyalty_x) != (face.loyalty, face.loyalty_x) {
            changed.push(Characteristic::Loyalty);
        }
        if printed.defense != face.defense {
            changed.push(Characteristic::Defense);
        }
        let source = if s.object(slot).face().is_face_down() {
            Source::FaceDown
        } else {
            Source::Card {
                card: values.record(t).0,
                permanent: None,
            }
        };
        self.push(AppliedLayer::Copiable, source, after, changed);
    }

    fn text(&mut self, s: &State<L>, slot: L::Slot, after: Derived<L>) {
        for effect in s.effects() {
            let here = match effect.affected {
                Affects::Object { slot: on, .. } => on == slot,
                Affects::Game => true,
                Affects::Player(_) | Affects::Set(_) => false,
            };
            if here && matches!(effect.payload, Payload::Text(_) | Payload::RulesText(_)) {
                self.push(
                    AppliedLayer::Text,
                    Source::Card {
                        card: effect.source,
                        permanent: None,
                    },
                    after,
                    vec![Characteristic::Text],
                );
            }
        }
    }

    fn elsewhere(&mut self, s: &State<L>, t: &GameTable, slot: L::Slot) {
        let own = Source::Card {
            card: s.definition(slot).record(t).0,
            permanent: None,
        };
        s.trace_elsewhere(t, slot, |reach, layer, values| {
            let mut after = self.current;
            after.colors = values.colors;
            after.types = values.types;
            after.supertypes = values.supertypes;
            after.subtypes = values.subtypes;
            if let Some(layer) = layer {
                let source = reach.map_or(own, |r| Source::Card {
                    card: s.definition(r.source).record(t).0,
                    permanent: Some(r.source),
                });
                self.push(AppliedLayer::Effect(layer), source, after, Vec::new());
            } else {
                let (p, tough) = s.copiable_pt(t, slot);
                after.power = p.into();
                after.toughness = tough.into();
                after.keywords = s.keywords(t, slot);
                self.base(s, t, slot, after);
                self.text(s, slot, after);
            }
        });
        if t.can(Capability::DefinesPt) {
            s.trace_pt(t, slot, &mut |layer, power, toughness| {
                let after = Derived {
                    power,
                    toughness,
                    ..self.current
                };
                self.push(AppliedLayer::Effect(layer), own, after, Vec::new());
            });
        }
    }
}

impl<L: Layout> Trace<L> for Watch<'_, L> {
    fn record(&mut self, s: &Rederive<'_, L>, stage: Stage<'_, L>) {
        let after = s.rows()[self.at];
        let (layer, source) = match stage {
            Stage::Base => return self.report.base(s, self.table, self.slot, after),
            Stage::Text => return self.report.text(s, self.slot, after),
            Stage::Designation => (Layer::Ability, Source::Designation),
            Stage::Counters => (Layer::PtModifying, Source::Counters),
            Stage::Effect(a) => {
                if after == self.report.current {
                    return;
                }
                let source = if let Some((from, _)) = a.from {
                    Source::Card {
                        card: a.source,
                        permanent: Some(s.battlefield()[position::<L>(from)]),
                    }
                } else if a.layer == Layer::ColorDefining {
                    Source::Card {
                        card: s.definition(self.slot).record(self.table).0,
                        permanent: Some(self.slot),
                    }
                } else if matches!(a.change, LayerChange::AddKeywords(_))
                    && s.keyword_counters()
                        .any(|(slot, _, time)| slot == self.slot && time == a.timestamp)
                {
                    Source::Counters
                } else {
                    Source::Card {
                        card: a.source,
                        permanent: None,
                    }
                };
                (a.layer, source)
            }
        };
        self.report
            .push(AppliedLayer::Effect(layer), source, after, Vec::new());
    }
}
