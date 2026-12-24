pub(super) fn message(code: &str) -> &str {
    match code {
        "KEY_NOT_FOUND"=>"API Key not found",
        "NO_VALUES_TO_UPDATE"=>"No values to update.",
        "SERVER_ONLY_PROPERTY"=>"The property you're trying to set can only be set from the server auth instance only.",
        "MEMBER_NOT_FOUND" => "Member not found",
        "TEAM_NOT_FOUND" => "Team not found",
        "ORGANIZATION_NOT_FOUND" => "Organization not found",
        "ORGANIZATION_SLUG_ALREADY_TAKEN" => "Organization slug already taken",
        "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_MEMBER" => "You are not allowed to delete this member",
        "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_MEMBER" => "You are not allowed to update this member",
        "YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_ORGANIZATION" => {
            "You are not allowed to create a new organization"
        }
        "USER_IS_NOT_A_MEMBER_OF_THE_TEAM" => "User is not a member of the team",
        "USER_IS_NOT_A_MEMBER_OF_THE_ORGANIZATION" => "User is not a member of the organization",
        "YOU_ARE_NOT_A_MEMBER_OF_THIS_ORGANIZATION" => "You are not a member of this organization",
        "YOU_DO_NOT_HAVE_AN_ACTIVE_TEAM" => "You do not have an active team",
        "UNABLE_TO_REMOVE_LAST_TEAM" => "Unable to remove last team",
        "YOU_ARE_NOT_ALLOWED_TO_DELETE_TEAMS_IN_THIS_ORGANIZATION" => {
            "You are not allowed to delete teams in this organization"
        }
        "YOU_ARE_NOT_ALLOWED_TO_LIST_INVITATIONS" => "You are not allowed to list invitations for this organization",
        "YOU_CANNOT_LEAVE_THE_ORGANIZATION_AS_THE_ONLY_OWNER" => "You cannot leave the organization as the only owner",
        "YOU_CANNOT_LEAVE_THE_ORGANIZATION_WITHOUT_AN_OWNER" => "You cannot leave the organization without an owner",
        "ORGANIZATION_ALREADY_EXISTS"=>"Organization already exists",
        "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_ORGANIZATION"=>"You are not allowed to update this organization",
        "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION"=>"You are not allowed to delete this organization",
        "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_ORGANIZATIONS"=>"You have reached the maximum number of organizations",
        "ORGANIZATION_DELETION_DISABLED"=>"Organization deletion is disabled",
        "USER_IS_ALREADY_A_MEMBER_OF_THIS_ORGANIZATION"=>"User is already a member of this organization",
        "ORGANIZATION_MEMBERSHIP_LIMIT_REACHED"=>"Organization membership limit reached",
        _ => code,
    }
}
