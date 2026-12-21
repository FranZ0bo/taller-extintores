-- Esquema inicial portable (SQLite con SQLx, estructurado para migrar fácil a PostgreSQL)

CREATE TABLE IF NOT EXISTS tandas (
    id                        TEXT PRIMARY KEY,
    folio                     TEXT NOT NULL UNIQUE,
    cliente_nombre            TEXT NOT NULL,
    cliente_ubicacion         TEXT NOT NULL DEFAULT '',
    tipo_servicio             TEXT NOT NULL CHECK (tipo_servicio IN ('mantenimiento', 'recarga', 'baja')),

    -- Almacenadas en formato ISO YYYY-MM-DD para ordenamiento confiable;
    -- expuestas y validadas estrictamente como DD/MM/AAAA en la API.
    fecha_recoleccion         TEXT NOT NULL,
    fecha_entrega             TEXT,

    cantidad_pqs              INTEGER NOT NULL DEFAULT 0 CHECK (cantidad_pqs >= 0),
    cantidad_co2              INTEGER NOT NULL DEFAULT 0 CHECK (cantidad_co2 >= 0),
    cantidad_h2o              INTEGER NOT NULL DEFAULT 0 CHECK (cantidad_h2o >= 0),
    cantidad_agentes_limpios  INTEGER NOT NULL DEFAULT 0 CHECK (cantidad_agentes_limpios >= 0),
    observaciones_capacidades TEXT NOT NULL DEFAULT '',

    extintores_rentados       INTEGER NOT NULL DEFAULT 0 CHECK (extintores_rentados >= 0),
    pruebas_hidrostaticas     INTEGER NOT NULL DEFAULT 0 CHECK (pruebas_hidrostaticas >= 0),

    tipo_servicio_collarin    TEXT CHECK (tipo_servicio_collarin IN ('mantenimiento', 'recarga')),
    mes_anio_servicio         TEXT,
    serie_inicio              INTEGER CHECK (serie_inicio > 0),
    serie_fin                 INTEGER CHECK (serie_fin >= serie_inicio),

    estado                    TEXT NOT NULL DEFAULT 'en_proceso'
                              CHECK (estado IN ('en_proceso', 'finalizada')),
    ciclo_actual              INTEGER NOT NULL DEFAULT 1 CHECK (ciclo_actual >= 1),
    creado_en                 TEXT NOT NULL,
    actualizado_en            TEXT NOT NULL,

    CHECK ((cantidad_pqs + cantidad_co2 + cantidad_h2o + cantidad_agentes_limpios) > 0),
    CHECK ((serie_inicio IS NULL AND serie_fin IS NULL) OR (serie_inicio IS NOT NULL AND serie_fin IS NOT NULL)),
    CHECK ((estado = 'en_proceso' AND fecha_entrega IS NULL) OR (estado = 'finalizada' AND fecha_entrega IS NOT NULL))
);

CREATE INDEX IF NOT EXISTS idx_tandas_estado
    ON tandas(estado, actualizado_en DESC);

CREATE INDEX IF NOT EXISTS idx_tandas_cliente
    ON tandas(cliente_nombre);

CREATE INDEX IF NOT EXISTS idx_tandas_series
    ON tandas(serie_inicio, serie_fin)
    WHERE serie_inicio IS NOT NULL;

CREATE TABLE IF NOT EXISTS tanda_pasos (
    id              TEXT PRIMARY KEY,
    tanda_id        TEXT NOT NULL REFERENCES tandas(id) ON DELETE CASCADE,
    ciclo           INTEGER NOT NULL CHECK (ciclo >= 1),
    paso_codigo     TEXT NOT NULL,
    es_subpaso      INTEGER NOT NULL DEFAULT 0 CHECK (es_subpaso IN (0, 1)),
    es_opcional     INTEGER NOT NULL DEFAULT 0 CHECK (es_opcional IN (0, 1)),
    completado      INTEGER NOT NULL DEFAULT 0 CHECK (completado IN (0, 1)),
    completado_por  TEXT,
    completado_en   TEXT,
    notas           TEXT NOT NULL DEFAULT '',
    UNIQUE (tanda_id, ciclo, paso_codigo)
);

CREATE INDEX IF NOT EXISTS idx_tanda_pasos_tanda_ciclo
    ON tanda_pasos(tanda_id, ciclo);

CREATE TABLE IF NOT EXISTS tanda_incidencias (
    id                TEXT PRIMARY KEY,
    tanda_id          TEXT NOT NULL REFERENCES tandas(id) ON DELETE CASCADE,
    ciclo_origen      INTEGER NOT NULL CHECK (ciclo_origen >= 1),
    paso_codigo       TEXT NOT NULL DEFAULT '6',
    tipo              TEXT NOT NULL DEFAULT 'fuga' CHECK (tipo IN ('fuga', 'nota')),
    descripcion       TEXT NOT NULL,
    equipos_afectados INTEGER CHECK (equipos_afectados IS NULL OR equipos_afectados > 0),
    reinicio_flujo    INTEGER NOT NULL DEFAULT 0 CHECK (reinicio_flujo IN (0, 1)),
    nuevo_ciclo       INTEGER CHECK (nuevo_ciclo IS NULL OR nuevo_ciclo > ciclo_origen),
    reportado_por     TEXT,
    creado_en         TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_incidencias_tanda
    ON tanda_incidencias(tanda_id, creado_en DESC);

CREATE TABLE IF NOT EXISTS tanda_eventos (
    id          TEXT PRIMARY KEY,
    tanda_id    TEXT NOT NULL REFERENCES tandas(id) ON DELETE CASCADE,
    tipo_evento TEXT NOT NULL,
    resumen     TEXT NOT NULL,
    operador    TEXT,
    creado_en   TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_eventos_tanda
    ON tanda_eventos(tanda_id, creado_en DESC);
