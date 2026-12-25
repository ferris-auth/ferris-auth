pub(super) fn team(code: &str) -> &str {
    match code {
        "YOU_ARE_NOT_ALLOWED_TO_CREATE_TEAMS_IN_THIS_ORGANIZATION" => {
            "You are not allowed to create teams in this organization"
        }
        "TEAM_NAME_ALREADY_EXISTS" => "Team name already exists",
        "TEAM_MEMBER_LIMIT_REACHED" => "Team member limit reached",
        "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_TEAMS" => "You have reached the maximum number of teams",
        "YOU_ARE_NOT_ALLOWED_TO_CREATE_A_NEW_TEAM_MEMBER" => "You are not allowed to create a new member",
        "YOU_ARE_NOT_ALLOWED_TO_REMOVE_A_TEAM_MEMBER" => "You are not allowed to remove a team member",
        "YOU_ARE_NOT_ALLOWED_TO_UPDATE_THIS_TEAM" => "You are not allowed to update this team",
        _ => code,
    }
}
