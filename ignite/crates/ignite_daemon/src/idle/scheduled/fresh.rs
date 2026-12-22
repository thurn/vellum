//! Makes a nightly batch's products current for its own commands before any check runs.

use std::path::Path;

use ignite_core::ids::TreeId;
use ignite_core::manifest::Family;
use ignite_core::traits::{Error, Result};

use super::meter::Meter;
use crate::checks::adapters;
use crate::idle::Idle;
use crate::server::Context;

impl Idle {
    /// Runs the build command of each product the family needs, in the batch's checkout and
    /// with the environment of the batch's own commands, and returns why the batch cannot run
    /// when one fails.
    ///
    /// The build manager can count a product as current when Cargo does not. On 2026-12-14 the
    /// nightly checkout moved to another commit and back, and on 2026-12-17 each batch moved to
    /// the newest promoted commit. Both nights, every `exhaust` command spent its 450-second
    /// share of the batch compiling the cards test binary and was stopped before any check
    /// reported, so the night ran no checks. When the product is current this is a Cargo
    /// no-op of about a second. When it is not, the compile happens here, charged as build time
    /// and without the per-command share, so the checks that follow only run.
    pub(super) fn freshen(
        &self,
        ctx: &Context,
        family: &Family,
        tree: &TreeId,
        path: &Path,
        meter: &Meter,
    ) -> Result<Option<String>> {
        let manifest = crate::manifests::in_tree(path, &ctx.config.repository.checks)
            .map_err(Error::Invalid)?
            .map_or_else(|| self.settings.manifest.get(), std::sync::Arc::new);
        for name in &family.needs {
            // A command that takes `{packages}` builds what each caller selects, so it has no
            // one command to repeat here.
            let Some(product) = manifest
                .products
                .get(name)
                .filter(|p| !p.outputs.is_empty() && !p.build.contains('{'))
            else {
                continue;
            };
            // The environment comes from the checkout's root and only the directory from the
            // product. On 2026-12-18 this build looked for the pack's `CARGO_HOME` beside
            // `engine/` instead of beside the checkout, found none, and compiled every registry
            // crate under the container's own `CARGO_HOME`. Each check command, which has the
            // pack's, then saw those crates at other paths and compiled them all again until its
            // 450-second share ended it, so no fuzz or exhaust batch of the night reported.
            let mut spec = self.command(
                adapters::words(&product.build),
                path,
                Vec::new(),
                tree,
                family,
            );
            if let Some(dir) = product.dir.as_deref() {
                spec.cwd = path.join(dir);
            }
            if meter.expired() {
                return Ok(Some("the nightly allocation expired".into()));
            }
            let run = meter.build(&spec);
            if run.exit != Some(0) {
                if meter.expired() && run.exit.is_none() {
                    return Ok(Some("the nightly allocation expired".into()));
                }
                return Ok(Some(format!(
                    "the build of {name} for this batch's commands ended with {:?}; its output is in {}",
                    run.exit,
                    run.output.display()
                )));
            }
        }
        Ok(None)
    }
}
