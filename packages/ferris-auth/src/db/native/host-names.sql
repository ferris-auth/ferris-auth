-- Host-managed teams compare the stored names exactly within their org.
CREATE TRIGGER team_name_create BEFORE INSERT ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE BINARY)
BEGIN SELECT RAISE(ABORT,'Team name already in use'); END;
CREATE TRIGGER team_name_change BEFORE UPDATE OF name ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE BINARY AND id<>OLD.id)
BEGIN SELECT RAISE(ABORT,'Team name already in use'); END;
