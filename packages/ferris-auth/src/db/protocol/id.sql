CREATE TRIGGER protocol_{table}_{event} BEFORE {event} ON {table}
                 WHEN {condition} BEGIN SELECT RAISE(ABORT,'Invalid protocol ID'); END;
