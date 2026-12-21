import { leerOperador } from "./utils.js";

let onUnauthorizedCb = null;

export function configurarOnUnauthorized(cb) {
  onUnauthorizedCb = cb;
}

async function request(path, options = {}) {
  const headers = {
    "Content-Type": "application/json",
    ...(options.headers || {}),
  };

  const operador = leerOperador();
  if (operador) {
    headers["X-Operador"] = operador;
  }

  const resp = await fetch(path, {
    credentials: "same-origin",
    ...options,
    headers,
  });

  const text = await resp.text();
  let data = null;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = { error: text };
    }
  }

  if (!resp.ok) {
    if (resp.status === 401 && !path.startsWith("/api/auth/") && onUnauthorizedCb) {
      onUnauthorizedCb();
    }
    const message = (data && data.error) || `Error HTTP ${resp.status}`;
    const err = new Error(message);
    err.status = resp.status;
    err.codigo = data && data.codigo;
    throw err;
  }

  return data;
}

export const api = {
  estadoAuth() {
    return request("/api/auth/estado");
  },

  login(clave) {
    return request("/api/auth/login", {
      method: "POST",
      body: JSON.stringify({ clave }),
    });
  },

  logout() {
    return request("/api/auth/logout", {
      method: "POST",
    });
  },

  listarTandas(estado = "en_proceso", q = "") {
    const params = new URLSearchParams();
    if (estado) params.set("estado", estado);
    if (q && q.trim()) params.set("q", q.trim());
    return request(`/api/tandas?${params.toString()}`);
  },

  crearTanda(payload) {
    return request("/api/tandas", {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  obtenerDetalle(id) {
    return request(`/api/tandas/${encodeURIComponent(id)}`);
  },

  actualizarTanda(id, payload) {
    return request(`/api/tandas/${encodeURIComponent(id)}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    });
  },

  togglePaso(id, codigo, completado, notas = undefined) {
    const body = { completado };
    if (notas !== undefined) body.notas = notas;
    return request(`/api/tandas/${encodeURIComponent(id)}/pasos/${encodeURIComponent(codigo)}`, {
      method: "PATCH",
      body: JSON.stringify(body),
    });
  },

  reportarFuga(id, payload) {
    return request(`/api/tandas/${encodeURIComponent(id)}/fugas`, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  registrarSeries(id, payload) {
    return request(`/api/tandas/${encodeURIComponent(id)}/registrar-series`, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  entregarTanda(id, fechaEntrega) {
    return request(`/api/tandas/${encodeURIComponent(id)}/entregar`, {
      method: "POST",
      body: JSON.stringify({ fecha_entrega: fechaEntrega }),
    });
  },

  sugerirClientes(q = "") {
    const qs = q ? `?q=${encodeURIComponent(q)}` : "";
    return request(`/api/clientes${qs}`);
  },

  siguienteSerie() {
    return request("/api/series/siguiente");
  },
};
