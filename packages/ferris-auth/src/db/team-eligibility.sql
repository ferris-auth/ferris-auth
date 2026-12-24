 AND (s."activeTeamId" IS NULL OR EXISTS(
  SELECT 1 FROM team t JOIN "teamMember" seat ON seat."teamId"=t.id
  WHERE t.id=s."activeTeamId" AND seat."userId"=s."userId"
    AND t."organizationId"=s."activeOrganizationId"))
