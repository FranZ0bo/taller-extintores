-- Sesiones persistentes para proteger la app cuando se expone a internet mediante ACCESS_CODE

CREATE TABLE IF NOT EXISTS sesiones (
    token       TEXT PRIMARY KEY,
    creado_en   TEXT NOT NULL,
    expira_en   TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_sesiones_expira ON sesiones(expira_en);
