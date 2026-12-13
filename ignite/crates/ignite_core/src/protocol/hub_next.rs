//! The idle workers and provider capacity a machine offers when it asks for a ticket.

use super::Reservation;
use crate::config::Os;
use crate::dispatch_pressure::DispatchPressure;
use crate::ids::{MachineId, SessionId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An idle pool member that could take a ticket.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdleWorker {
    pub session: SessionId,
    pub app: String,
    /// The model tiers the worker's app can run, such as `opus` or `sonnet`.
    pub models: Vec<String>,
    /// The IDs behind these tiers, so the hub can match a family-specific plan window.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub model_ids: BTreeMap<String, String>,
    /// The model ID an untiered ticket will run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
}

/// `POST /next`: what a machine has free.
// Each flag is a separate field of the request, which older daemons leave out.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MachineFree {
    pub machine: MachineId,
    pub os: Os,
    /// Workers offered by an older daemon. A daemon sending room can omit this list.
    #[serde(default)]
    pub idle_workers: Vec<IdleWorker>,
    pub free_ticket_trees: u32,
    /// The cores the machine's scheduler has free at this moment. Dispatch tests a ticket's
    /// expected cores against it only when `admit_cores` is missing.
    pub free_cores: f64,
    /// The cores the machine admits tickets against: all the cores its scheduler hands out. The
    /// hub tests a ticket's expected cores against this less the expected cores of the tickets
    /// in progress on the machine or reserved for it ([`crate::dispatch::room`]), not against
    /// `free_cores`, because a landing that fills the scheduler for a minute says nothing about
    /// room for a ticket whose worker will spend its first minutes reading and editing. A
    /// daemon that predates it sends none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admit_cores: Option<f64>,
    /// The machine's current disk and build-queue pressure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pressure: Option<DispatchPressure>,
    /// The families the machine can run; empty means every family.
    pub families: Vec<String>,
    /// The machine's registered name, which a `needs:<name>` label asks for. The hub fills it
    /// from the machine's registration.
    #[serde(default)]
    pub name: Option<String>,
    /// Offer only justiciar tickets. A daemon asks this way for its last idle worker while its
    /// pool has more than one, so a pool whose other workers all hold stuck tickets still has
    /// a worker for the justiciar ticket that would free them.
    #[serde(default)]
    pub justiciar_only: bool,
    /// Offer only a ticket that holds `master` back (a justiciar or regression ticket). A
    /// checks-only machine gets none while it already holds one. A daemon asks this way while its own pool is
    /// paused (`ignite pool pause`): a pause stops new feature work, but `master` must not stay
    /// stuck behind it.
    #[serde(default)]
    pub master_only: bool,
    /// Answer `{"nothing": "<reason>"}` instead of `null` when no ticket fits, so the daemon can
    /// show in `ignite status` why its idle workers are idle ([`NextReply`]). A daemon that
    /// predates it sends none and gets `null`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub explain: bool,
    /// How many more workers can start and which providers can run them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<Room>,
    /// The capabilities the machine offers (`[capabilities]` in `ignite.toml`), which every
    /// need of a ticket must be among. The hub fills it from the configuration it published;
    /// `None` offers every capability, as when no `[capabilities]` table is published.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<Vec<String>>,
    /// Ask on behalf of the cloud pseudo-machine (`[pool.cloud]`) instead of the asking
    /// machine. Only the machine `[pool.cloud] launcher` names may ask this way; the hub then
    /// answers as for the machine `cloud`, under the fleet's cloud policy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cloud: bool,
    /// For the cloud pseudo-machine, `[pool.cloud] refuse_paths`: path patterns, as in a family's
    /// `inputs`, such that a ticket naming a matching file is not offered. The hub fills it; a
    /// daemon sends none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refuse_paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    pub start: u32,
    pub providers: Vec<ProviderOffer>,
    /// Memory pressure also blocks tickets that would otherwise bypass `start`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub memory_pressed: bool,
}

/// A provider whose CLI has passed its probe on an asking machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderOffer {
    pub name: String,
    pub tiers: Vec<String>,
    /// Model IDs make family-specific holds work even when a tier has a different name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub model_ids: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<String>,
}

/// The hub's answer to `POST /next`: a reservation, or nothing with the reason when the request
/// set `explain` and the hub knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextReply {
    Reserved(Reservation),
    Nothing(Option<String>),
}

/// `POST /next`'s body on the wire: a reservation, `{"nothing": "<reason>"}`, or `null`.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum NextWire {
    Reserved(Reservation),
    Nothing { nothing: String },
}

impl Serialize for NextReply {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Reserved(r) => r.serialize(serializer),
            Self::Nothing(None) => serializer.serialize_none(),
            Self::Nothing(Some(reason)) => NextWire::Nothing {
                nothing: reason.clone(),
            }
            .serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for NextReply {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<NextWire>::deserialize(deserializer)? {
            Some(NextWire::Reserved(r)) => Self::Reserved(r),
            Some(NextWire::Nothing { nothing }) => Self::Nothing(Some(nothing)),
            None => Self::Nothing(None),
        })
    }
}
