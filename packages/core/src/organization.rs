use super::{Plugin, Registry};

/// Explicit policy for the standalone organization API. Existing
/// registrations keep interactive creation and deletion disabled.
#[derive(Clone, Copy, Debug)]
pub struct OrganizationOptions {
    pub teams: bool,
    pub active_teams: bool,
    pub allow_user_to_create_organization: bool,
    pub disable_organization_deletion: bool,
    pub organization_limit: Option<usize>,
    pub membership_limit: usize,
    pub invitation_limit: usize,
    pub invitation_expires_in: u32,
    pub default_team: bool,
    pub maximum_teams: Option<usize>,
    pub maximum_members_per_team: Option<usize>,
    pub allow_removing_all_teams: bool,
}
impl Default for OrganizationOptions {
    fn default() -> Self {
        Self {
            teams: false,
            active_teams: false,
            allow_user_to_create_organization: false,
            disable_organization_deletion: true,
            organization_limit: None,
            membership_limit: 100,
            invitation_limit: 100,
            invitation_expires_in: 172800,
            default_team: true,
            maximum_teams: None,
            maximum_members_per_team: None,
            allow_removing_all_teams: false,
        }
    }
}

impl Registry {
    pub fn organization_options(&self) -> Option<OrganizationOptions> {
        self.0.iter().find_map(|plugin| match plugin {
            Plugin::Organization { teams } => Some(OrganizationOptions {
                teams: *teams,
                ..Default::default()
            }),
            Plugin::OrganizationWith(opts) => Some(*opts),
            _ => None,
        })
    }
    pub fn active_teams(&self)->bool{
        self.organization_options().is_some_and(|o| o.active_teams)
    }
    pub fn teams(&self) -> bool {
        self.organization_options().is_some_and(|o| o.teams)
    }
}
