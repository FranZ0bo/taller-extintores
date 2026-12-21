export function esc(value) {
  return String(value ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function hoyDdMmAaaa() {
  const now = new Date();
  const dd = String(now.getDate()).padStart(2, "0");
  const mm = String(now.getMonth() + 1).padStart(2, "0");
  const yyyy = String(now.getFullYear());
  return `${dd}/${mm}/${yyyy}`;
}

export function hoyIso() {
  const now = new Date();
  const dd = String(now.getDate()).padStart(2, "0");
  const mm = String(now.getMonth() + 1).padStart(2, "0");
  const yyyy = String(now.getFullYear());
  return `${yyyy}-${mm}-${dd}`;
}

export function mesAnioActual() {
  const now = new Date();
  const mm = String(now.getMonth() + 1).padStart(2, "0");
  const yyyy = String(now.getFullYear());
  return `${mm}/${yyyy}`;
}

export function isoADdMmAaaa(iso) {
  if (!iso || !/^\d{4}-\d{2}-\d{2}$/.test(iso)) return "";
  const [y, m, d] = iso.split("-");
  return `${d}/${m}/${y}`;
}

export function ddMmAaaaAIso(str) {
  if (!str || !/^\d{2}\/\d{2}\/\d{4}$/.test(str.trim())) return "";
  const [d, m, y] = str.trim().split("/");
  return `${y}-${m}-${d}`;
}

export function formatearFechaHora(isoUtc) {
  if (!isoUtc) return "";
  const d = new Date(isoUtc);
  if (Number.isNaN(d.getTime())) return isoUtc;
  const dd = String(d.getDate()).padStart(2, "0");
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const hh = String(d.getHours()).padStart(2, "0");
  const mi = String(d.getMinutes()).padStart(2, "0");
  return `${dd}/${mm} ${hh}:${mi}`;
}

export function leerOperador() {
  try {
    return (localStorage.getItem("taller_operador") || "").trim();
  } catch {
    return "";
  }
}

export function guardarOperador(nombre) {
  try {
    localStorage.setItem("taller_operador", (nombre || "").trim());
  } catch {
    // Sin acceso a storage en modo restringido
  }
}

function escaparCsv(val) {
  const s = String(val ?? "");
  if (/[",\r\n]/.test(s)) {
    return `"${s.replace(/"/g, '""')}"`;
  }
  return s;
}

export function exportarTandasCsv(tandas, filtro = "tandas") {
  const encabezados = [
    "Folio",
    "Cliente / Condominio",
    "Ubicación",
    "Tipo Servicio",
    "Estado",
    "Fecha Recolección",
    "Fecha Entrega",
    "PQS (kg)",
    "CO2 (lb)",
    "H2O (L)",
    "Agentes Limpios",
    "Total Extintores",
    "Collarines Requeridos",
    "Servicio Collarín",
    "Mes/Año",
    "Serie Inicio",
    "Serie Fin",
    "Rentados",
    "Pruebas Hidrostáticas",
    "Ciclo Actual",
    "Avance",
    "Fugas",
    "Observaciones Capacidades",
  ];

  const filas = tandas.map((t) => [
    t.folio,
    t.cliente_nombre,
    t.cliente_ubicacion,
    t.tipo_servicio_etiqueta,
    t.estado === "finalizada" ? "Finalizada" : "En proceso",
    t.fecha_recoleccion,
    t.fecha_entrega || "",
    t.cantidad_pqs,
    t.cantidad_co2,
    t.cantidad_h2o,
    t.cantidad_agentes_limpios,
    t.total_extintores,
    t.collarines_requeridos,
    t.tipo_servicio_collarin || "",
    t.mes_anio_servicio || "",
    t.serie_inicio ?? "",
    t.serie_fin ?? "",
    t.extintores_rentados,
    t.pruebas_hidrostaticas,
    t.ciclo_actual,
    `${t.pasos_completados}/${t.total_pasos}`,
    t.total_fugas,
    t.observaciones_capacidades,
  ]);

  const lineas = [encabezados, ...filas]
    .map((fila) => fila.map(escaparCsv).join(","))
    .join("\r\n");

  const bom = "\uFEFF";
  const blob = new Blob([bom + lineas], { type: "text/csv;charset=utf-8;" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  const fecha = hoyIso();
  a.href = url;
  a.download = `taller-extintores-${filtro}-${fecha}.csv`;
  document.body.appendChild(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
