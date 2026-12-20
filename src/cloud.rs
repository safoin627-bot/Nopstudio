use anyhow::{bail, Result};

pub struct RobloxSession {
    pub authenticated: bool,
    pub user_label: Option<String>,
}

impl RobloxSession {
    pub async fn sign_in_with_open_cloud_key(&mut self, api_key_configured: bool) -> Result<()> {
        if !api_key_configured {
            bail!("No Open Cloud API key or approved OAuth session provided.");
        }
        self.authenticated = true;
        self.user_label = Some("OpenCloudSession".into());
        Ok(())
    }

    pub async fn search_creator_store(&self, _query: &str) -> Result<Vec<String>> {
        Ok(vec![])
    }
}
