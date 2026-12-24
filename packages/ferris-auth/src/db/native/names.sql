-- Native SQLite has no composite team name or case-insensitive login keys.
CREATE TRIGGER team_name_create BEFORE INSERT ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE NOCASE)
BEGIN SELECT RAISE(IGNORE); END;
CREATE TRIGGER team_name_change BEFORE UPDATE OF name ON team
 WHEN EXISTS(SELECT 1 FROM team WHERE organizationId=NEW.organizationId
             AND name=NEW.name COLLATE NOCASE AND id<>OLD.id)
BEGIN SELECT RAISE(IGNORE); END;
