import { api, configurarOnUnauthorized } from "./api.js";
import { crearClienteWs } from "./ws.js";
import { esc, exportarTandasCsv, guardarOperador, leerOperador } from "./utils.js";
import { renderTablero } from "./views/tablero.js";
import { renderNuevaTanda } from "./views/nueva_tanda.js";
import { renderDetalleTanda } from "./views/detalle_tanda.js";

const mainEl = document.getElementById("app-main");
const wsStatusEl = document.getElementById("ws-status");
const wsStatusTextEl = document.getElementById("ws-status-text");
const operadorNombreEl = document.getElementById("operador-nombre");
const toastRegionEl = document.getElementById("toast-region");
const btnCerrarSesion = document.getElementById("btn-cerrar-sesion");
const btnInstalarPwa = document.getElementById("btn-instalar-pwa");

const modalFuga = document.getElementById("modal-fuga");
const formFuga = document.getElementById("form-fuga");
const modalEditar = document.getElementById("modal-editar");
const formEditar = document.getElementById("form-editar");
const modalOperador = document.getElementById("modal-operador");
const formOperador = document.getElementById("form-operador");

const state = {
  vista: "tablero",
  tandaActivaId: null,
  filtroEstado: "en_proceso",
  busqueda: "",
  tandas: [],
  clientesSugeridos: [],
  detalle: null,
  cargandoTablero: false,
  errorTablero: null,
  cargandoDetalle: false,
  errorDetalle: null,
  wsEstado: "offline",
  requiereClave: false,
  autenticado: false,
};

let busquedaTimer = null;
let tandaModalActual = null;
let wsCliente = null;

function mostrarToast(texto, tipo = "info") {
  const el = document.createElement("div");
  el.className = `toast ${tipo === "warn" ? "toast-warn" : tipo === "ok" ? "toast-ok" : ""}`;
  el.textContent = texto;
  toastRegionEl.appendChild(el);
  setTimeout(() => {
    el.remove();
  }, 4200);
}

function actualizarIndicadorOperador() {
  const nombre = leerOperador();
  operadorNombreEl.textContent = nombre || "Sin asignar";
  if (btnCerrarSesion) {
    btnCerrarSesion.hidden = !(state.requiereClave && state.autenticado);
  }
}

function actualizarNavActiva() {
  document.querySelectorAll("[data-nav]").forEach((el) => {
    const target = el.getAttribute("data-nav");
    if (state.autenticado && target === state.vista) {
      el.setAttribute("aria-current", "page");
    } else {
      el.removeAttribute("aria-current");
    }
  });
}

function actualizarEstadoWs(status) {
  state.wsEstado = status;
  wsStatusEl.classList.remove("ws-live", "ws-connecting", "ws-offline");
  if (status === "live") {
    wsStatusEl.classList.add("ws-live");
    wsStatusTextEl.textContent = "En vivo";
  } else if (status === "connecting") {
    wsStatusEl.classList.add("ws-connecting");
    wsStatusTextEl.textContent = "Conectando";
  } else {
    wsStatusEl.classList.add("ws-offline");
    wsStatusTextEl.textContent = state.autenticado ? "Reconectando" : "Bloqueado";
  }
}

function conectarWsSiCorresponde() {
  if (!state.autenticado) return;
  if (wsCliente) return;
  wsCliente = crearClienteWs({
    onStatus: actualizarEstadoWs,
    onEvent: manejarEventoWs,
  });
}

function desconectarWs() {
  if (wsCliente) {
    wsCliente.cerrar();
    wsCliente = null;
  }
  actualizarEstadoWs("offline");
}

function renderPantallaAcceso() {
  actualizarNavActiva();
  const operadorActual = leerOperador();

  mainEl.innerHTML = `
    <section class="panel auth-shell" aria-label="Acceso al taller">
      <h1>Acceso al Taller</h1>
      <p class="helper-text" style="margin-bottom:1rem;">
        Ingresa la clave compartida del equipo para ver y actualizar las tandas en tiempo real desde este dispositivo.
      </p>
      <form id="form-login-taller" class="form-grid" novalidate>
        <div class="field">
          <label for="login-clave">Clave de acceso del taller *</label>
          <input id="login-clave" name="clave" type="password" required autocomplete="current-password" placeholder="Ingresa la clave">
        </div>
        <div class="field">
          <label for="login-operador">Tu nombre o iniciales (opcional)</label>
          <input id="login-operador" name="operador" type="text" maxlength="60" value="${esc(
            operadorActual
          )}" placeholder="Tu nombre o iniciales">
        </div>
        <p id="login-error" class="form-error" role="alert" hidden></p>
        <button type="submit" id="btn-login" class="btn btn-primary">Entrar al tablero</button>
      </form>
    </section>
  `;

  const form = mainEl.querySelector("#form-login-taller");
  const errEl = mainEl.querySelector("#login-error");
  const btn = mainEl.querySelector("#btn-login");
  const claveInput = mainEl.querySelector("#login-clave");
  claveInput.focus();

  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    errEl.hidden = true;
    btn.disabled = true;

    const clave = form.clave.value.trim();
    const operador = form.operador.value.trim();

    try {
      await api.login(clave);
      if (operador) {
        guardarOperador(operador);
      }
      state.autenticado = true;
      actualizarIndicadorOperador();
      conectarWsSiCorresponde();
      await navegar();
    } catch (err) {
      errEl.textContent = err.message || "Clave incorrecta.";
      errEl.hidden = false;
      btn.disabled = false;
      claveInput.focus();
    }
  });
}

function parsearRuta() {
  const hash = (window.location.hash || "#tablero").replace(/^#/, "");
  if (hash === "nueva") {
    return { vista: "nueva", id: null };
  }
  if (hash.startsWith("tanda/")) {
    const id = decodeURIComponent(hash.slice("tanda/".length));
    if (id) return { vista: "detalle", id };
  }
  return { vista: "tablero", id: null };
}

async function cargarTablero(silencioso = false) {
  if (!state.autenticado) return;
  if (!silencioso) {
    state.cargandoTablero = true;
    state.errorTablero = null;
    if (state.vista === "tablero") renderizarVistaActual();
  }
  try {
    state.tandas = await api.listarTandas(state.filtroEstado, state.busqueda);
    state.errorTablero = null;
  } catch (err) {
    if (err.status === 401) return;
    state.errorTablero = err.message || "Error de red al consultar tandas.";
  } finally {
    state.cargandoTablero = false;
    if (state.autenticado && state.vista === "tablero") renderizarVistaActual();
  }
}

async function cargarDetalle(id, silencioso = false) {
  if (!state.autenticado) return;
  if (!silencioso) {
    state.cargandoDetalle = true;
    state.errorDetalle = null;
    if (state.vista === "detalle") renderizarVistaActual();
  }
  try {
    state.detalle = await api.obtenerDetalle(id);
    state.errorDetalle = null;
  } catch (err) {
    if (err.status === 401) return;
    state.errorDetalle = err.message || "Error al obtener la tanda.";
  } finally {
    state.cargandoDetalle = false;
    if (state.autenticado && state.vista === "detalle" && state.tandaActivaId === id) {
      renderizarVistaActual();
    }
  }
}

async function cargarNuevaTanda() {
  if (!state.autenticado) return;
  try {
    state.clientesSugeridos = await api.sugerirClientes();
  } catch {
    state.clientesSugeridos = [];
  }
  if (state.autenticado && state.vista === "nueva") renderizarVistaActual();
}

function renderizarVistaActual() {
  if (!state.autenticado) {
    renderPantallaAcceso();
    return;
  }

  actualizarNavActiva();

  if (state.vista === "tablero") {
    const focoBusqueda = document.activeElement && document.activeElement.id === "busqueda-tablero";
    const selStart = focoBusqueda ? document.activeElement.selectionStart : null;

    renderTablero(
      mainEl,
      {
        tandas: state.tandas,
        filtroEstado: state.filtroEstado,
        busqueda: state.busqueda,
        cargando: state.cargandoTablero,
        error: state.errorTablero,
      },
      {
        onCambiarEstado(nuevoEstado) {
          state.filtroEstado = nuevoEstado;
          cargarTablero();
        },
        onBuscar(valor) {
          state.busqueda = valor;
          clearTimeout(busquedaTimer);
          busquedaTimer = setTimeout(() => cargarTablero(true), 180);
        },
        onReintentar() {
          cargarTablero();
        },
        onLimpiarFiltros() {
          state.filtroEstado = "todas";
          state.busqueda = "";
          cargarTablero();
        },
        onExportarCsv() {
          exportarTandasCsv(state.tandas, state.filtroEstado);
          mostrarToast("Archivo CSV descargado para Excel.", "ok");
        },
      }
    );

    if (focoBusqueda) {
      const inp = mainEl.querySelector("#busqueda-tablero");
      if (inp) {
        inp.focus();
        if (selStart != null) inp.setSelectionRange(selStart, selStart);
      }
    }
    return;
  }

  if (state.vista === "nueva") {
    renderNuevaTanda(mainEl, state.clientesSugeridos, {
      async onCrear(payload) {
        const creada = await api.crearTanda(payload);
        if (state.wsEstado !== "live") {
          mostrarToast(`Tanda folio ${creada.folio} creada.`, "ok");
        }
        window.location.hash = `#tanda/${encodeURIComponent(creada.id)}`;
      },
    });
    return;
  }

  if (state.vista === "detalle") {
    renderDetalleTanda(
      mainEl,
      {
        detalle: state.detalle,
        cargando: state.cargandoDetalle,
        error: state.errorDetalle,
      },
      {
        onReintentar() {
          if (state.tandaActivaId) cargarDetalle(state.tandaActivaId);
        },
        async onTogglePaso(tandaId, codigo, completado) {
          state.detalle = await api.togglePaso(tandaId, codigo, completado);
          renderizarVistaActual();
        },
        onAbrirFuga(tanda) {
          tandaModalActual = tanda;
          formFuga.reset();
          formFuga.querySelector("#fuga-reiniciar").checked = true;
          const errEl = formFuga.querySelector("#fuga-error");
          errEl.hidden = true;
          errEl.textContent = "";
          modalFuga.showModal();
          formFuga.querySelector("#fuga-descripcion").focus();
        },
        onAbrirEditar(tanda) {
          tandaModalActual = tanda;
          formEditar.cliente_nombre.value = tanda.cliente_nombre;
          formEditar.cliente_ubicacion.value = tanda.cliente_ubicacion || "";
          formEditar.extintores_rentados.value = String(tanda.extintores_rentados || 0);
          formEditar.pruebas_hidrostaticas.value = String(tanda.pruebas_hidrostaticas || 0);
          formEditar.mes_anio_servicio.value = tanda.mes_anio_servicio || "";
          formEditar.observaciones_capacidades.value = tanda.observaciones_capacidades || "";
          const errEl = formEditar.querySelector("#edit-error");
          errEl.hidden = true;
          errEl.textContent = "";
          modalEditar.showModal();
          formEditar.cliente_nombre.focus();
        },
        onSugerirSerie() {
          return api.siguienteSerie();
        },
        async onRegistrarSeries(tandaId, payload) {
          state.detalle = await api.registrarSeries(tandaId, payload);
          if (state.wsEstado !== "live") {
            mostrarToast("Paso 11 completado: collarines y series registrados.", "ok");
          }
          renderizarVistaActual();
        },
        async onEntregar(tandaId, fechaEntrega) {
          state.detalle = await api.entregarTanda(tandaId, fechaEntrega);
          if (state.wsEstado !== "live") {
            mostrarToast(`Tanda entregada el ${fechaEntrega} y archivada.`, "ok");
          }
          renderizarVistaActual();
        },
        onError(msg) {
          mostrarToast(msg || "Ocurrió un error al guardar.", "warn");
        },
      }
    );
  }
}

async function navegar() {
  if (!state.autenticado) {
    renderPantallaAcceso();
    return;
  }

  const ruta = parsearRuta();
  state.vista = ruta.vista;
  state.tandaActivaId = ruta.id;

  if (ruta.vista === "tablero") {
    state.detalle = null;
    await cargarTablero();
  } else if (ruta.vista === "nueva") {
    state.detalle = null;
    renderizarVistaActual();
    await cargarNuevaTanda();
  } else if (ruta.vista === "detalle") {
    state.detalle = null;
    await cargarDetalle(ruta.id);
  }
}

function manejarEventoWs(msg) {
  if (!msg || !msg.type) return;

  switch (msg.type) {
    case "conectado":
      return;

    case "tanda_creada": {
      const t = msg.payload && msg.payload.tanda;
      if (t) {
        mostrarToast(`Nueva tanda: Folio ${t.folio} (${t.cliente_nombre})`, "info");
      }
      if (state.vista === "tablero") cargarTablero(true);
      return;
    }

    case "tanda_actualizada": {
      const t = msg.payload && msg.payload.tanda;
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && t && state.tandaActivaId === t.id) {
        cargarDetalle(t.id, true);
      }
      return;
    }

    case "paso_actualizado": {
      const p = msg.payload;
      if (!p) return;
      const quien = p.operador ? `${p.operador} ` : "";
      const accion = p.completado ? "completó" : "desmarcó";
      mostrarToast(`${quien}${accion} Paso ${p.paso_codigo} (${p.pasos_completados}/12)`, "info");
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && state.tandaActivaId === p.tanda_id) {
        cargarDetalle(p.tanda_id, true);
      }
      return;
    }

    case "fuga_reportada": {
      const p = msg.payload;
      if (!p) return;
      const msgTxt = p.reinicio_flujo
        ? `Fuga reportada: se reinició flujo al Ciclo ${p.ciclo_actual}`
        : "Fuga reportada en prueba de presión";
      mostrarToast(msgTxt, "warn");
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && state.tandaActivaId === p.tanda_id) {
        cargarDetalle(p.tanda_id, true);
      }
      return;
    }

    case "series_registradas": {
      const p = msg.payload;
      if (!p) return;
      mostrarToast("Collarines y rango de series registrados (Paso 11).", "ok");
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && state.tandaActivaId === p.tanda_id) {
        cargarDetalle(p.tanda_id, true);
      }
      return;
    }

    case "tanda_entregada": {
      const p = msg.payload;
      if (!p) return;
      mostrarToast(`Tanda entregada (${p.fecha_entrega}) y archivada.`, "ok");
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && state.tandaActivaId === p.tanda_id) {
        cargarDetalle(p.tanda_id, true);
      }
      return;
    }

    case "resync_requerido": {
      if (state.vista === "tablero") cargarTablero(true);
      if (state.vista === "detalle" && state.tandaActivaId) {
        cargarDetalle(state.tandaActivaId, true);
      }
      return;
    }
  }
}

// Controladores de modales
document.querySelectorAll("[data-close-modal]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const dlg = document.getElementById(btn.getAttribute("data-close-modal"));
    if (dlg && dlg.open) dlg.close();
  });
});

[modalFuga, modalEditar, modalOperador].forEach((dlg) => {
  dlg.addEventListener("click", (e) => {
    if (e.target === dlg) dlg.close();
  });
});

formFuga.addEventListener("submit", async (e) => {
  e.preventDefault();
  if (!tandaModalActual) return;

  const errEl = formFuga.querySelector("#fuga-error");
  const btn = formFuga.querySelector("#btn-confirmar-fuga");
  errEl.hidden = true;
  btn.disabled = true;

  const eqVal = formFuga.equipos_afectados.value.trim();
  const payload = {
    descripcion: formFuga.descripcion.value.trim(),
    equipos_afectados: eqVal ? Number.parseInt(eqVal, 10) : null,
    reiniciar_desde_paso_1: formFuga.reiniciar_desde_paso_1.checked,
  };

  try {
    state.detalle = await api.reportarFuga(tandaModalActual.id, payload);
    modalFuga.close();
    renderizarVistaActual();
  } catch (err) {
    errEl.textContent = err.message || "Error al registrar la fuga.";
    errEl.hidden = false;
  } finally {
    btn.disabled = false;
  }
});

formEditar.addEventListener("submit", async (e) => {
  e.preventDefault();
  if (!tandaModalActual) return;

  const errEl = formEditar.querySelector("#edit-error");
  const btn = formEditar.querySelector("#btn-guardar-editar");
  errEl.hidden = true;
  btn.disabled = true;

  const payload = {
    cliente_nombre: formEditar.cliente_nombre.value.trim(),
    cliente_ubicacion: formEditar.cliente_ubicacion.value.trim(),
    extintores_rentados: Number.parseInt(formEditar.extintores_rentados.value || "0", 10) || 0,
    pruebas_hidrostaticas:
      Number.parseInt(formEditar.pruebas_hidrostaticas.value || "0", 10) || 0,
    mes_anio_servicio: formEditar.mes_anio_servicio.value.trim() || null,
    observaciones_capacidades: formEditar.observaciones_capacidades.value.trim(),
  };

  try {
    await api.actualizarTanda(tandaModalActual.id, payload);
    modalEditar.close();
    await cargarDetalle(tandaModalActual.id, true);
    mostrarToast("Datos logísticos actualizados.", "ok");
  } catch (err) {
    errEl.textContent = err.message || "Error al guardar los cambios.";
    errEl.hidden = false;
  } finally {
    btn.disabled = false;
  }
});

function abrirModalOperador() {
  const input = document.getElementById("input-operador");
  input.value = leerOperador();
  actualizarIndicadorOperador();
  modalOperador.showModal();
  input.focus();
}

document.getElementById("btn-operador").addEventListener("click", abrirModalOperador);
document.getElementById("btn-operador-mobile").addEventListener("click", abrirModalOperador);

formOperador.addEventListener("submit", (e) => {
  e.preventDefault();
  const input = document.getElementById("input-operador");
  guardarOperador(input.value);
  actualizarIndicadorOperador();
  modalOperador.close();
  mostrarToast("Operador actualizado en este dispositivo.", "ok");
});

if (btnCerrarSesion) {
  btnCerrarSesion.addEventListener("click", async () => {
    try {
      await api.logout();
    } catch {
      // Ignorar si ya estaba vencida
    }
    state.autenticado = false;
    desconectarWs();
    modalOperador.close();
    actualizarIndicadorOperador();
    renderPantallaAcceso();
  });
}

configurarOnUnauthorized(() => {
  if (!state.autenticado) return;
  state.autenticado = false;
  desconectarWs();
  actualizarIndicadorOperador();
  renderPantallaAcceso();
});

window.addEventListener("hashchange", navegar);

// Registro de Service Worker y boton nativo de instalacion PWA en celulares
if ("serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    navigator.serviceWorker.register("/sw.js").catch(() => {
      // Continuar sin cache offline si el navegador bloquea Service Worker
    });
  });
}

let eventoInstalacionPwa = null;
window.addEventListener("beforeinstallprompt", (e) => {
  e.preventDefault();
  eventoInstalacionPwa = e;
  if (btnInstalarPwa) {
    btnInstalarPwa.hidden = false;
  }
});

if (btnInstalarPwa) {
  btnInstalarPwa.addEventListener("click", async () => {
    if (!eventoInstalacionPwa) return;
    eventoInstalacionPwa.prompt();
    try {
      await eventoInstalacionPwa.userChoice;
    } catch {
      // Ignorar cancelacion
    }
    eventoInstalacionPwa = null;
    btnInstalarPwa.hidden = true;
  });
}

window.addEventListener("appinstalled", () => {
  eventoInstalacionPwa = null;
  if (btnInstalarPwa) btnInstalarPwa.hidden = true;
  mostrarToast("App instalada en tu dispositivo.", "ok");
});

async function iniciarApp() {
  actualizarIndicadorOperador();
  try {
    const auth = await api.estadoAuth();
    state.requiereClave = Boolean(auth.requiere_clave);
    state.autenticado = Boolean(auth.autenticado);
  } catch (err) {
    mainEl.innerHTML = `
      <div class="state-box" role="alert">
        <h2>Sin conexión con el servidor</h2>
        <p>${esc(err.message || "No se pudo conectar al servidor del taller.")}</p>
        <button type="button" id="btn-reintentar-inicio" class="btn btn-primary">Reintentar</button>
      </div>
    `;
    const btn = mainEl.querySelector("#btn-reintentar-inicio");
    if (btn) btn.addEventListener("click", iniciarApp);
    return;
  }

  actualizarIndicadorOperador();

  if (state.autenticado) {
    conectarWsSiCorresponde();
    await navegar();
  } else {
    actualizarEstadoWs("offline");
    renderPantallaAcceso();
  }
}

iniciarApp();
