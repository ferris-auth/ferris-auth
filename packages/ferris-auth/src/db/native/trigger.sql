CREATE TRIGGER policy_{table}_{event} BEFORE {event} ON {table}
                 WHEN {deny} BEGIN SELECT RAISE(ABORT,'Invalid {table} binding'); END;
