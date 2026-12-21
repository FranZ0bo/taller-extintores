import { esc } from "../utils.js";

function renderBadges(t) {
  const chips = [];
  if (t.cantidad_pqs > 0) {
    chips.push(`<span class="badge badge-pqs">PQS: ${t.cantidad_pqs}</span>`);
  }
  if (t.cantidad_co2 > 0) {
    chips.push(`<span class="badge">CO2: ${t.cantidad_co2}</span>`);
  }
  if (t.cantidad_h2o > 0) {
    chips.push(`<span class="badge">H2O: ${t.cantidad_h2o}</span>`);
  }
  if (t.cantidad_agentes_limpios > 0) {
    chips.push(`<span class="badge">Limpios: ${t.cantidad_agentes_limpios}</span>`);
  }
  chips.push(`<span class="badge">Total: ${t.total_extintores}</span>`);

  if (t.extintores_rentados > 0) {
    chips.push(`<span class="badge badge-warn">Rentados: ${t.extintores_rentados}</span>`);
  }
  if (t.pruebas_hidrostaticas > 0) {
    chips.push(`<span class="badge">Hidro: ${t.pruebas_hidrostaticas}</span>`);
  }
  if (t.serie_inicio != null && t.serie_fin != null) {
    chips.push(
      `<span class="badge badge-ok">Series: ${t.serie_inicio}-${t.serie_fin}</span>`
    );
  }
  return chips.join("");
}

function renderCard(t) {
  const pct = Math.round((t.pasos_completados / t.total_pasos) * 100);
  const esFinalizada = t.estado === "finalizada";
  const cardClass = [
    "tanda-card",
    esFinalizada ? "is-finalizada" : "",
    !esFinalizada && t.total_fugas > 0 ? "has-fuga" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const estadoBadge = esFinalizada
    ? `<span class="badge badge-ok">Finalizada</span>`
    : `<span class="badge badge-accent">${esc(t.tipo_servicio_etiqueta)}</span>`;

  const cicloBadge =
    t.ciclo_actual > 1
      ? `<span class="badge badge-warn">Ciclo ${t.ciclo_actual} (Retrabajo)</span>`
      : "";

  const fugaBadge =
    t.total_fugas > 0
      ? `<span class="badge badge-warn">Fugas: ${t.total_fugas}</span>`
      : "";

  const entregaTxt = t.fecha_entrega
    ? `Entrega: <strong>${esc(t.fecha_entrega)}</strong>`
    : `Entrega: <span>Pendiente (Paso 12)</span>`;

  return `
    <article class="${cardClass}" data-tanda-id="${esc(t.id)}">
      <div class="tanda-card-top">
        <div>
          <span class="folio-tag">Folio ${esc(t.folio)}</span>
          <h2 class="tanda-cliente">${esc(t.cliente_nombre)}</h2>
          ${
            t.cliente_ubicacion
              ? `<p class="tanda-ubicacion">${esc(t.cliente_ubicacion)}</p>`
              : ""
          }
        </div>
        <div class="badges-row">
          ${estadoBadge}
        </div>
      </div>

      <div class="tanda-meta tabular">
        <span>Recolección: <strong>${esc(t.fecha_recoleccion)}</strong></span>
        <span>${entregaTxt}</span>
      </div>

      <div class="badges-row">
        ${renderBadges(t)}
        ${cicloBadge}
        ${fugaBadge}
      </div>

      <div class="progress-block">
        <div class="progress-header">
          <span>Paso ${t.pasos_completados}/${t.total_pasos}</span>
          <span>${pct}%</span>
        </div>
        <div class="progress-track" role="progressbar" aria-valuenow="${t.pasos_completados}" aria-valuemin="0" aria-valuemax="${t.total_pasos}" aria-label="Progreso de tanda folio ${esc(t.folio)}">
          <div class="progress-fill ${esFinalizada ? "done" : ""}" style="width: ${pct}%"></div>
        </div>
      </div>

      <div class="tanda-card-footer">
        <span class="helper-text tabular">Collarines req.: ${t.collarines_requeridos}</span>
        <a href="#tanda/${encodeURIComponent(t.id)}" class="btn btn-secondary">
          ${esFinalizada ? "Ver archivo" : "Abrir checklist"}
        </a>
      </div>
    </article>
  `;
}

export function renderTablero(container, state, handlers) {
  const { tandas, filtroEstado, busqueda, cargando, error } = state;

  const activas = tandas.filter((t) => t.estado === "en_proceso");
  const totalEquipos = tandas.reduce((acc, t) => acc + t.total_extintores, 0);
  const totalCollarines = tandas.reduce((acc, t) => acc + t.collarines_requeridos, 0);
  const totalRentados = tandas.reduce((acc, t) => acc + t.extintores_rentados, 0);

  let contenidoListado = "";
  if (cargando && tandas.length === 0) {
    contenidoListado = `
      <div class="state-box" role="status">
        <h2>Cargando tandas del taller</h2>
        <p>Consultando órdenes de servicio activas e históricas...</p>
      </div>
    `;
  } else if (error) {
    contenidoListado = `
      <div class="state-box" role="alert">
        <h2>No se pudo cargar el tablero</h2>
        <p>${esc(error)}</p>
        <button type="button" id="btn-reintentar-tablero" class="btn btn-primary">Reintentar</button>
      </div>
    `;
  } else if (tandas.length === 0) {
    const tieneFiltro = busqueda.trim().length > 0 || filtroEstado !== "en_proceso";
    contenidoListado = `
      <div class="state-box">
        <h2>${tieneFiltro ? "Sin tandas en esta vista" : "Aún no hay tandas en proceso"}</h2>
        <p>${
          tieneFiltro
            ? "No hay registros que coincidan con el filtro o búsqueda actual."
            : "Registra la primera orden de servicio física para comenzar el seguimiento en tiempo real."
        }</p>
        <div class="header-actions" style="justify-content:center;">
          ${
            tieneFiltro
              ? `<button type="button" id="btn-limpiar-filtros" class="btn btn-secondary">Ver todas las tandas</button>`
              : ""
          }
          <a href="#nueva" class="btn btn-primary">+ Registrar nueva tanda</a>
        </div>
      </div>
    `;
  } else {
    contenidoListado = `<section class="tandas-grid" aria-label="Lista de tandas">${tandas
      .map(renderCard)
      .join("")}</section>`;
  }

  container.innerHTML = `
    <div class="view-header">
      <div>
        <h1>Tablero de Tandas en Taller</h1>
        <p class="view-subtitle">Seguimiento colaborativo en tiempo real de mantenimiento, recarga y entregas.</p>
      </div>
      <div class="header-actions">
        <button type="button" id="btn-exportar-csv" class="btn btn-secondary" ${
          tandas.length === 0 ? "disabled" : ""
        }>
          Exportar CSV
        </button>
        <a href="#nueva" class="btn btn-primary">+ Nueva tanda</a>
      </div>
    </div>

    <section class="summary-strip" aria-label="Totales visibles en el filtro actual">
      <div class="summary-item">
        <span class="summary-label">Tandas mostradas</span>
        <span class="summary-value">${tandas.length}</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Equipos totales</span>
        <span class="summary-value">${totalEquipos}</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Collarines (PQS)</span>
        <span class="summary-value">${totalCollarines}</span>
      </div>
      <div class="summary-item">
        <span class="summary-label">Rentados en cliente</span>
        <span class="summary-value">${totalRentados}</span>
      </div>
    </section>

    <section class="filter-bar" aria-label="Filtros del tablero">
      <div class="segmented" role="group" aria-label="Filtrar por estado">
        <button type="button" class="tab-btn" data-estado="en_proceso" aria-pressed="${filtroEstado === "en_proceso"}">
          En proceso${filtroEstado === "en_proceso" ? ` (${activas.length})` : ""}
        </button>
        <button type="button" class="tab-btn" data-estado="finalizada" aria-pressed="${filtroEstado === "finalizada"}">
          Finalizadas
        </button>
        <button type="button" class="tab-btn" data-estado="todas" aria-pressed="${filtroEstado === "todas"}">
          Todas
        </button>
      </div>

      <div class="search-wrap">
        <label for="busqueda-tablero" class="skip-link">Buscar por folio, cliente o ubicación</label>
        <input
          id="busqueda-tablero"
          type="search"
          value="${esc(busqueda)}"
          placeholder="Buscar folio, cliente o ubicación..."
          autocomplete="off"
        >
      </div>
    </section>

    <div id="tablero-resultados">
      ${contenidoListado}
    </div>
  `;

  container.querySelectorAll("[data-estado]").forEach((btn) => {
    btn.addEventListener("click", () => {
      handlers.onCambiarEstado(btn.getAttribute("data-estado"));
    });
  });

  const inputBusqueda = container.querySelector("#busqueda-tablero");
  if (inputBusqueda) {
    inputBusqueda.addEventListener("input", (e) => {
      handlers.onBuscar(e.target.value);
    });
  }

  const btnReintentar = container.querySelector("#btn-reintentar-tablero");
  if (btnReintentar) {
    btnReintentar.addEventListener("click", handlers.onReintentar);
  }

  const btnLimpiar = container.querySelector("#btn-limpiar-filtros");
  if (btnLimpiar) {
    btnLimpiar.addEventListener("click", handlers.onLimpiarFiltros);
  }

  const btnCsv = container.querySelector("#btn-exportar-csv");
  if (btnCsv && handlers.onExportarCsv) {
    btnCsv.addEventListener("click", handlers.onExportarCsv);
  }
}
