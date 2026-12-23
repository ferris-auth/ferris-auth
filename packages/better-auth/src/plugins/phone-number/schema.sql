ALTER TABLE user ADD COLUMN phoneNumber TEXT;
ALTER TABLE user ADD COLUMN phoneNumberVerified INTEGER NOT NULL DEFAULT 0
 CHECK(phoneNumberVerified IN (0,1) AND (phoneNumber IS NOT NULL OR phoneNumberVerified=0)
 AND (role!='virtual' OR phoneNumber IS NULL));
CREATE UNIQUE INDEX phone_unique ON user(phoneNumber);
CREATE TABLE phone_otp(
 userId TEXT PRIMARY KEY NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 id TEXT UNIQUE NOT NULL CHECK(length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 digest BLOB NOT NULL,
 expires INTEGER NOT NULL,
 sent INTEGER NOT NULL DEFAULT 0,
 attempts INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE phone_rate(
 bucket BLOB NOT NULL,
 at INTEGER NOT NULL
);
CREATE INDEX phone_window ON phone_rate(bucket,at);
CREATE INDEX phone_cleanup ON phone_rate(at);
CREATE TRIGGER phone_changed AFTER UPDATE OF phoneNumber,phoneNumberVerified,
 role,banned,twoFactorEnabled ON user
BEGIN DELETE FROM phone_otp WHERE userId=OLD.id; END;
CREATE TRIGGER phone_privilege AFTER INSERT ON member WHEN NEW.role!='member'
BEGIN DELETE FROM phone_otp WHERE userId=NEW.userId; END;
CREATE TRIGGER phone_role AFTER UPDATE ON member WHEN NEW.role!='member'
BEGIN DELETE FROM phone_otp WHERE userId=NEW.userId; END;
