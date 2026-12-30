//! A fleet machine's requests for delegated commands ([`DelegateHub`]) and fleet runs
//! ([`FleetRunHub`]), on the private listener.

use ignite_core::protocol::delegation::{
    DELEGATIONS_ROUTE, DelegationAsk, DelegationJob, NEXT_ROUTE, PROGRESS_SUFFIX,
};
use ignite_core::traits::Result;

use super::HubClient;
use super::response::decode;
use crate::delegate::DelegateHub;
use crate::delegate::fleet_run::FleetRunHub;

impl FleetRunHub for HubClient {
    fn progress(&self, id: &str, line: &str) -> Result<()> {
        let path = format!("{DELEGATIONS_ROUTE}/{id}{PROGRESS_SUFFIX}");
        let url = format!("{}{path}", self.base);
        let answer = self.with_retries(&path, None, || {
            self.authorized(self.agent.put(&url))
                .header("Content-Type", "text/plain; charset=utf-8")
                .send(line.as_bytes())
        })?;
        let _: serde_json::Value = decode(&path, &self.ok(&path, answer)?.body)?;
        Ok(())
    }
}

impl DelegateHub for HubClient {
    fn next(&self, ask: &DelegationAsk) -> Result<Option<DelegationJob>> {
        self.post(NEXT_ROUTE, ask)
    }

    fn stopped(&self, id: &str, line: &str) -> Result<()> {
        FleetRunHub::progress(self, id, line)
    }

    fn finish(&self, id: &str, body: &[u8]) -> Result<()> {
        let path = format!("{DELEGATIONS_ROUTE}/{id}");
        let url = format!("{}{path}", self.base);
        let answer = self.with_retries(&path, None, || {
            self.authorized(self.agent.put(&url))
                .header("Content-Type", "application/octet-stream")
                .send(body)
        })?;
        let _: serde_json::Value = decode(&path, &self.ok(&path, answer)?.body)?;
        Ok(())
    }
}
