import {
  ddMmAaaaAIso,
  esc,
  formatearFechaHora,
  hoyDdMmAaaa,
  hoyIso,
  isoADdMmAaaa,
} from "../utils.js";

function renderGuiaEtiquetado(guia) {
  const agentesHtml = guia.agentes
    .map(
      (a) => `
      <div class="agent-chip">
        <strong>${esc(a.clave)}: ${a.cantidad} (${esc(a.unidad)})</strong>
        <span>${esc(a.nombre)}</span>
        <div class="helper-text">${a.lleva_collarin ? "Etiqueta + Collarín" : "Solo etiqueta (sin collarín)"}</div>
      </div>
    `
    )
    .join("");

  return `
    <div class="label-guide">
      <div class="label-guide-head">
        <div>
          <strong>Referencia visual para perforación de etiquetas</strong>
          <div class="helper-text">Servicio: <strong>${esc(guia.tipo_servicio)}</strong> | Total etiquetas: <strong>${guia.total_extintores}</strong></div>
        </div>
        <div class="perforacion-pill" aria-label="Perforar únicamente mes y año ${esc(guia.mes_anio)}">
          Perforar MM/AAAA: ${esc(guia.mes_anio)}
        </div>
      </div>
      <div class="label-agents-grid">${agentesHtml}</div>
      ${
        guia.observaciones_capacidades
          ? `<p class="helper-text" style="margin-top:0.5rem;"><strong>Capacidades:</strong> ${esc(
              guia.observaciones_capacidades
            )}</p>`
          : ""
      }
    </div>
  `;
}

function renderPaso11Form(detalle) {
  const t = detalle.tanda;
  const esFinalizada = t.estado === "finalizada";
  const bloqueado = !detalle.puede_registrar_series && !esFinalizada;
  const requiereCollarines = t.collarines_requeridos > 0;
  const servicioDefault =
    t.tipo_servicio_collarin || (t.tipo_servicio === "recarga" ? "recarga" : "mantenimiento");

  if (esFinalizada) {
    const rangoTxt =
      t.serie_inicio != null && t.serie_fin != null
        ? `Series ${t.serie_inicio} a ${t.serie_fin} (${t.collarines_requeridos} collarines)`
        : "Sin collarines (0 PQS elegibles)";
    return `
      <div class="step-action-box">
        <strong>Registro archivado:</strong> ${esc(rangoTxt)} | Servicio en collarín: ${esc(
      t.tipo_servicio_collarin || t.tipo_servicio_etiqueta
    )} | Mes/Año: ${esc(t.mes_anio_servicio)}
      </div>
    `;
  }

  return `
    <div class="step-action-box">
      ${
        bloqueado
          ? `<p class="helper-text">Completa los pasos 1 al 10 (incluyendo 4.1 Apretar válvulas) para habilitar el registro de collarines y series.</p>`
          : ""
      }
      <form id="form-paso-11" class="form-grid" novalidate>
        <div class="field-row">
          <div class="field">
            <label for="p11-servicio">Servicio marcado en collarín *</label>
            <select id="p11-servicio" name="tipo_servicio_collarin" ${bloqueado ? "disabled" : ""}>
              <option value="mantenimiento" ${servicioDefault === "mantenimiento" ? "selected" : ""}>Mantenimiento</option>
              <option value="recarga" ${servicioDefault === "recarga" ? "selected" : ""}>Recarga</option>
            </select>
          </div>
          <div class="field">
            <label for="p11-mes-anio">Mes y año (MM/AAAA) *</label>
            <input id="p11-mes-anio" name="mes_anio_servicio" type="text" maxlength="7" value="${esc(
              t.mes_anio_servicio
            )}" placeholder="MM/AAAA" ${bloqueado ? "disabled" : ""}>
          </div>
        </div>

        ${
          requiereCollarines
            ? `
          <div class="field-row">
            <div class="field">
              <label for="p11-inicio">Serie inicio (PQS) *</label>
              <input id="p11-inicio" name="serie_inicio" type="number" min="1" step="1" inputmode="numeric" value="${
                t.serie_inicio ?? ""
              }" placeholder="Ej. 5001" ${bloqueado ? "disabled" : ""}>
            </div>
            <div class="field">
              <label for="p11-fin">Serie fin (PQS) *</label>
              <input id="p11-fin" name="serie_fin" type="number" min="1" step="1" inputmode="numeric" value="${
                t.serie_fin ?? ""
              }" placeholder="Ej. ${t.collarines_requeridos > 1 ? 5000 + t.collarines_requeridos : 5001}" ${
                bloqueado ? "disabled" : ""
              }>
            </div>
          </div>

          <div class="header-actions" style="justify-content:space-between;align-items:center;">
            <span id="p11-conteo" class="helper-text tabular">
              Collarines requeridos: <strong>${t.collarines_requeridos}</strong> (solo PQS; CO2 y H2O excluidos).
            </span>
            <button type="button" id="btn-sugerir-serie" class="btn btn-secondary" ${
              bloqueado ? "disabled" : ""
            }>
              Sugerir siguiente serie
            </button>
          </div>
        `
            : `
          <p class="helper-text">
            Esta tanda requiere <strong>0 collarines</strong> (sin equipos PQS elegibles). Solo confirma el mes/año y registra el paso 11.
          </p>
        `
        }

        <p id="p11-error" class="form-error" role="alert" hidden></p>

        <div class="header-actions">
          <button type="submit" id="btn-guardar-series" class="btn btn-primary" ${
            bloqueado ? "disabled" : ""
          }>
            ${t.serie_inicio != null ? "Actualizar series y paso 11" : "Registrar series y completar Paso 11"}
          </button>
        </div>
      </form>
    </div>
  `;
}

function renderPaso12Form(detalle) {
  const t = detalle.tanda;
  if (t.estado === "finalizada") {
    return `
      <div class="step-action-box">
        <strong>Entregada el ${esc(t.fecha_entrega)}</strong>. Tanda finalizada y archivada.
      </div>
    `;
  }

  const bloqueado = !detalle.puede_entregar;
  const hoyStr = hoyDdMmAaaa();
  const hoyIsoStr = hoyIso();

  return `
    <div class="step-action-box">
      ${
        bloqueado
          ? `<p class="helper-text"><strong>Fecha de entrega bloqueada:</strong> completa todos los pasos del 1 al 11 (incluyendo 4.1) para habilitar la entrega.</p>`
          : ""
      }
      <form id="form-paso-12" class="form-grid" novalidate>
        <div class="field">
          <label for="p12-fecha">Fecha de entrega al condominio (DD/MM/AAAA) *</label>
          <div class="date-input-group">
            <input id="p12-fecha" name="fecha_entrega" type="text" maxlength="10" value="${
              bloqueado ? "" : esc(hoyStr)
            }" placeholder="${bloqueado ? "Bloqueada hasta Paso 11" : "DD/MM/AAAA"}" ${
    bloqueado ? "disabled" : ""
  }>
            <button type="button" id="p12-fecha-btn" class="btn btn-secondary" ${
              bloqueado ? "disabled" : ""
            }>Calendario</button>
            <input id="p12-fecha-picker" type="date" class="date-picker-hidden" tabindex="-1" value="${esc(
              hoyIsoStr
            )}" aria-hidden="true" ${bloqueado ? "disabled" : ""}>
          </div>
        </div>
        <p id="p12-error" class="form-error" role="alert" hidden></p>
        <div class="header-actions">
          <button type="submit" id="btn-confirmar-entrega" class="btn btn-ok" ${
            bloqueado ? "disabled" : ""
          }>
            Confirmar entrega y archivar tanda
          </button>
        </div>
      </form>
    </div>
  `;
}

function renderPasoItem(paso, detalle) {
  const t = detalle.tanda;
  const esFinalizada = t.estado === "finalizada";
  const esEspecial11o12 = paso.codigo === "11" || paso.codigo === "12";

  const clases = [
    "step-item",
    paso.es_subpaso ? "is-subpaso" : "",
    paso.completado ? "is-done" : "",
  ]
    .filter(Boolean)
    .join(" ");

  const checkLabel = paso.completado
    ? `Desmarcar paso ${paso.codigo}: ${paso.titulo}`
    : `Marcar como completado paso ${paso.codigo}: ${paso.titulo}`;

  const checkBtn = esEspecial11o12
    ? `<span class="step-check-btn ${paso.completado ? "checked" : "locked"}" aria-hidden="true">${
        paso.completado ? "OK" : esc(paso.codigo)
      }</span>`
    : `<button
        type="button"
        class="step-check-btn ${paso.completado ? "checked" : ""}"
        data-toggle-paso="${esc(paso.codigo)}"
        data-completado="${paso.completado ? "1" : "0"}"
        aria-pressed="${paso.completado ? "true" : "false"}"
        aria-label="${esc(checkLabel)}"
        ${esFinalizada ? "disabled" : ""}
      >${paso.completado ? "OK" : esc(paso.codigo)}</button>`;

  const metaCompletado = paso.completado
    ? `<div class="step-meta">Completado${
        paso.completado_por ? ` por <strong>${esc(paso.completado_por)}</strong>` : ""
      }${paso.completado_en ? ` el ${esc(formatearFechaHora(paso.completado_en))}` : ""}${
        paso.notas ? ` | ${esc(paso.notas)}` : ""
      }</div>`
    : "";

  let bloqueExtra = "";
  if (paso.codigo === "4" && paso.recordatorio_dinamico) {
    bloqueExtra = `<div class="step-callout"><strong>Recordatorio de collarines:</strong> ${esc(
      paso.recordatorio_dinamico
    )}</div>`;
  } else if (paso.codigo === "6") {
    bloqueExtra = `
      <div class="header-actions" style="margin-top:0.6rem;">
        <button type="button" id="btn-abrir-fuga" class="btn btn-danger" ${
          esFinalizada ? "disabled" : ""
        }>
          Reportar Fuga (6.1)
        </button>
      </div>
    `;
  } else if (paso.codigo === "8") {
    bloqueExtra = renderGuiaEtiquetado(detalle.guia_etiquetado);
  } else if (paso.codigo === "11") {
    bloqueExtra = renderPaso11Form(detalle);
  } else if (paso.codigo === "12") {
    bloqueExtra = renderPaso12Form(detalle);
  }

  return `
    <li class="${clases}">
      <div class="step-row">
        ${checkBtn}
        <div class="step-content">
          <div class="step-title-line">
            <span class="step-code">Paso ${esc(paso.codigo)}</span>
            <span class="step-title">${esc(paso.titulo)}</span>
            ${paso.es_opcional ? `<span class="badge">Opcional</span>` : ""}
          </div>
          ${metaCompletado}
          ${bloqueExtra}
        </div>
      </div>
    </li>
  `;
}

export function renderDetalleTanda(container, state, handlers) {
  const { detalle, cargando, error } = state;

  if (cargando && !detalle) {
    container.innerHTML = `
      <div class="state-box" role="status">
        <h2>Cargando detalle de tanda</h2>
        <p>Obteniendo checklist de 12 pasos e historial de incidencias...</p>
      </div>
    `;
    return;
  }

  if (error || !detalle) {
    container.innerHTML = `
      <div class="state-box" role="alert">
        <h2>No se pudo cargar la tanda</h2>
        <p>${esc(error || "La tanda solicitada no existe.")}</p>
        <div class="header-actions" style="justify-content:center;">
          <a href="#tablero" class="btn btn-secondary">Volver al tablero</a>
          <button type="button" id="btn-reintentar-detalle" class="btn btn-primary">Reintentar</button>
        </div>
      </div>
    `;
    const btnR = container.querySelector("#btn-reintentar-detalle");
    if (btnR) btnR.addEventListener("click", handlers.onReintentar);
    return;
  }

  const t = detalle.tanda;
  const pct = Math.round((t.pasos_completados / t.total_pasos) * 100);
  const esFinalizada = t.estado === "finalizada";

  const incidenciasHtml =
    detalle.incidencias.length === 0
      ? `<p class="helper-text">Sin fugas ni incidencias reportadas en esta tanda.</p>`
      : detalle.incidencias
          .map(
            (inc) => `
        <div class="incidencia-item">
          <strong>Fuga en Ciclo ${inc.ciclo_origen}${
              inc.equipos_afectados ? ` (${inc.equipos_afectados} equipos)` : ""
            }</strong>
          <div>${esc(inc.descripcion)}</div>
          <small>
            ${
              inc.reinicio_flujo
                ? `Reinició flujo al Ciclo ${inc.nuevo_ciclo}`
                : "Registrada sin reinicio"
            }${inc.reportado_por ? ` | Reportó: ${esc(inc.reportado_por)}` : ""} | ${esc(
              formatearFechaHora(inc.creado_en)
            )}
          </small>
        </div>
      `
          )
          .join("");

  const historialCiclosHtml =
    detalle.historial_ciclos.length === 0
      ? ""
      : `
      <section class="panel" aria-label="Historial de ciclos anteriores">
        <h2>Historial de ciclos anteriores</h2>
        <p class="helper-text" style="margin-bottom:0.65rem;">Registro conservado antes de cada retrabajo por fuga.</p>
        ${detalle.historial_ciclos
          .map((c) => {
            const completados = c.pasos.filter((p) => !p.es_subpaso && p.completado).length;
            return `
              <details class="cycle-details">
                <summary>Ciclo ${c.ciclo} (${completados}/12 pasos completados)</summary>
                <ul class="mini-steps">
                  ${c.pasos
                    .map(
                      (p) =>
                        `<li>[${p.completado ? "OK" : "--"}] Paso ${esc(p.codigo)}: ${esc(
                          p.titulo
                        )}${p.completado_por ? ` (${esc(p.completado_por)})` : ""}</li>`
                    )
                    .join("")}
                </ul>
              </details>
            `;
          })
          .join("")}
      </section>
    `;

  const eventosHtml =
    detalle.eventos.length === 0
      ? `<p class="helper-text">Sin eventos registrados.</p>`
      : detalle.eventos
          .map(
            (ev) => `
        <div class="evento-item">
          <div>${esc(ev.resumen)}</div>
          <small>${ev.operador ? `${esc(ev.operador)} | ` : ""}${esc(
              formatearFechaHora(ev.creado_en)
            )}</small>
        </div>
      `
          )
          .join("");

  container.innerHTML = `
    <div class="view-header">
      <div>
        <h1>Folio ${esc(t.folio)} | ${esc(t.cliente_nombre)}</h1>
        <p class="view-subtitle">
          ${t.cliente_ubicacion ? `${esc(t.cliente_ubicacion)} | ` : ""}${esc(
    t.tipo_servicio_etiqueta
  )} | Ciclo ${t.ciclo_actual}${t.ciclo_actual > 1 ? " (Retrabajo)" : ""}
        </p>
      </div>
      <div class="header-actions">
        <a href="#tablero" class="btn btn-secondary">Volver al tablero</a>
        <button type="button" id="btn-imprimir-orden" class="btn btn-secondary">Imprimir / PDF</button>
        ${
          !esFinalizada
            ? `<button type="button" id="btn-editar-tanda" class="btn btn-secondary">Editar logística</button>`
            : `<span class="badge badge-ok" style="align-self:center;padding:0.5rem 0.75rem;">Archivada</span>`
        }
      </div>
    </div>

    <section class="panel" aria-label="Resumen de orden de servicio">
      <div class="meta-grid tabular">
        <div class="meta-cell">
          <small>Fecha de recolección</small>
          <strong>${esc(t.fecha_recoleccion)}</strong>
        </div>
        <div class="meta-cell">
          <small>Fecha de entrega</small>
          <strong>${t.fecha_entrega ? esc(t.fecha_entrega) : "Bloqueada (Paso 12)"}</strong>
        </div>
        <div class="meta-cell">
          <small>Total / Collarines req.</small>
          <strong>${t.total_extintores} equipos / ${t.collarines_requeridos} PQS</strong>
        </div>
        <div class="meta-cell">
          <small>Rango de series</small>
          <strong>${
            t.serie_inicio != null && t.serie_fin != null
              ? `${t.serie_inicio} a ${t.serie_fin}`
              : t.collarines_requeridos === 0
              ? "No aplica (0 PQS)"
              : "Pendiente (Paso 11)"
          }</strong>
        </div>
      </div>

      <div class="badges-row" style="margin-bottom:0.75rem;">
        <span class="badge badge-pqs">PQS: ${t.cantidad_pqs}</span>
        <span class="badge">CO2: ${t.cantidad_co2}</span>
        <span class="badge">H2O: ${t.cantidad_h2o}</span>
        ${
          t.cantidad_agentes_limpios > 0
            ? `<span class="badge">Agentes limpios: ${t.cantidad_agentes_limpios}</span>`
            : ""
        }
        ${
          t.extintores_rentados > 0
            ? `<span class="badge badge-warn">Rentados: ${t.extintores_rentados}</span>`
            : ""
        }
        ${
          t.pruebas_hidrostaticas > 0
            ? `<span class="badge">Pruebas hidrostáticas: ${t.pruebas_hidrostaticas}</span>`
            : ""
        }
      </div>

      ${
        t.observaciones_capacidades
          ? `<p class="helper-text" style="margin-bottom:0.75rem;"><strong>Observaciones de capacidades:</strong> ${esc(
              t.observaciones_capacidades
            )}</p>`
          : ""
      }

      <div class="progress-block">
        <div class="progress-header">
          <span>Avance Ciclo ${t.ciclo_actual}: Paso ${t.pasos_completados}/${t.total_pasos}</span>
          <span>${pct}%</span>
        </div>
        <div class="progress-track" role="progressbar" aria-valuenow="${t.pasos_completados}" aria-valuemin="0" aria-valuemax="${t.total_pasos}">
          <div class="progress-fill ${esFinalizada ? "done" : ""}" style="width: ${pct}%"></div>
        </div>
      </div>
    </section>

    <div class="detail-layout">
      <section class="panel" aria-label="Checklist de 12 pasos">
        <h2>Checklist de Mantenimiento (Ciclo ${t.ciclo_actual})</h2>
        <ol class="checklist">
          ${detalle.checklist_actual.map((p) => renderPasoItem(p, detalle)).join("")}
        </ol>
      </section>

      <aside>
        <section class="panel" aria-label="Incidencias y fugas">
          <h2>Incidencias de fuga (${detalle.incidencias.length})</h2>
          ${incidenciasHtml}
        </section>

        ${historialCiclosHtml}

        <section class="panel" aria-label="Bitácora de actividad">
          <h2>Actividad en tiempo real</h2>
          ${eventosHtml}
        </section>
      </aside>
    </div>

    <section class="print-signatures" aria-hidden="true">
      <div class="signature-box">
        <div class="signature-line">Entregó (Taller de Extintores)</div>
      </div>
      <div class="signature-box">
        <div class="signature-line">Recibió (${esc(t.cliente_nombre)})</div>
      </div>
    </section>
  `;

  // Eventos de toggles de pasos 1..10, 2.1, 4.1
  container.querySelectorAll("[data-toggle-paso]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const codigo = btn.getAttribute("data-toggle-paso");
      const actual = btn.getAttribute("data-completado") === "1";
      btn.disabled = true;
      try {
        await handlers.onTogglePaso(t.id, codigo, !actual);
      } catch (err) {
        btn.disabled = false;
        handlers.onError(err.message);
      }
    });
  });

  // Botón Reportar Fuga (6.1)
  const btnFuga = container.querySelector("#btn-abrir-fuga");
  if (btnFuga) {
    btnFuga.addEventListener("click", () => handlers.onAbrirFuga(t));
  }

  // Botón Editar logística
  const btnEditar = container.querySelector("#btn-editar-tanda");
  if (btnEditar) {
    btnEditar.addEventListener("click", () => handlers.onAbrirEditar(t));
  }

  // Botón Imprimir / PDF
  const btnImprimir = container.querySelector("#btn-imprimir-orden");
  if (btnImprimir) {
    btnImprimir.addEventListener("click", () => window.print());
  }

  // Formulario Paso 11 (Collarines y Series)
  const form11 = container.querySelector("#form-paso-11");
  if (form11) {
    const inicioInput = form11.querySelector("#p11-inicio");
    const finInput = form11.querySelector("#p11-fin");
    const conteoEl = form11.querySelector("#p11-conteo");
    const err11 = form11.querySelector("#p11-error");
    const btnSugerir = form11.querySelector("#btn-sugerir-serie");

    function actualizarConteoSeries() {
      if (!inicioInput || !finInput || !conteoEl) return;
      const ini = Number.parseInt(inicioInput.value, 10);
      const fin = Number.parseInt(finInput.value, 10);
      if (Number.isFinite(ini) && Number.isFinite(fin) && fin >= ini) {
        const cant = fin - ini + 1;
        const ok = cant === t.collarines_requeridos;
        conteoEl.innerHTML = `Rango capturado: <strong>${cant}</strong> collarines | Requeridos: <strong>${t.collarines_requeridos}</strong> (${
          ok ? "Coincide" : "No coincide"
        })`;
      } else {
        conteoEl.innerHTML = `Collarines requeridos: <strong>${t.collarines_requeridos}</strong> (solo PQS; CO2 y H2O excluidos).`;
      }
    }

    if (inicioInput && finInput) {
      inicioInput.addEventListener("input", actualizarConteoSeries);
      finInput.addEventListener("input", actualizarConteoSeries);
      actualizarConteoSeries();
    }

    if (btnSugerir && inicioInput && finInput) {
      btnSugerir.addEventListener("click", async () => {
        btnSugerir.disabled = true;
        try {
          const sug = await handlers.onSugerirSerie();
          const ini = sug.siguiente_serie_sugerida;
          const fin = ini + t.collarines_requeridos - 1;
          inicioInput.value = String(ini);
          finInput.value = String(fin);
          actualizarConteoSeries();
        } catch (err) {
          err11.textContent = err.message;
          err11.hidden = false;
        } finally {
          btnSugerir.disabled = false;
        }
      });
    }

    form11.addEventListener("submit", async (e) => {
      e.preventDefault();
      err11.hidden = true;
      const btnGuardar = form11.querySelector("#btn-guardar-series");
      btnGuardar.disabled = true;

      const payload = {
        tipo_servicio_collarin: form11.tipo_servicio_collarin.value,
        mes_anio_servicio: form11.mes_anio_servicio.value.trim(),
        serie_inicio:
          inicioInput && inicioInput.value.trim() !== ""
            ? Number.parseInt(inicioInput.value, 10)
            : null,
        serie_fin:
          finInput && finInput.value.trim() !== ""
            ? Number.parseInt(finInput.value, 10)
            : null,
      };

      try {
        await handlers.onRegistrarSeries(t.id, payload);
      } catch (err) {
        err11.textContent = err.message || "Error al registrar series.";
        err11.hidden = false;
        btnGuardar.disabled = false;
      }
    });
  }

  // Formulario Paso 12 (Entrega al condominio)
  const form12 = container.querySelector("#form-paso-12");
  if (form12) {
    const fechaTxt = form12.querySelector("#p12-fecha");
    const fechaPicker = form12.querySelector("#p12-fecha-picker");
    const fechaBtn = form12.querySelector("#p12-fecha-btn");
    const err12 = form12.querySelector("#p12-error");

    if (fechaBtn && fechaPicker) {
      fechaBtn.addEventListener("click", () => {
        if (typeof fechaPicker.showPicker === "function") {
          fechaPicker.showPicker();
        } else {
          fechaPicker.focus();
          fechaPicker.click();
        }
      });
    }

    if (fechaPicker && fechaTxt) {
      fechaPicker.addEventListener("change", () => {
        const converted = isoADdMmAaaa(fechaPicker.value);
        if (converted) fechaTxt.value = converted;
      });
      fechaTxt.addEventListener("blur", () => {
        const iso = ddMmAaaaAIso(fechaTxt.value);
        if (iso) fechaPicker.value = iso;
      });
    }

    form12.addEventListener("submit", async (e) => {
      e.preventDefault();
      err12.hidden = true;
      const btnEntrega = form12.querySelector("#btn-confirmar-entrega");
      btnEntrega.disabled = true;
      try {
        await handlers.onEntregar(t.id, fechaTxt.value.trim());
      } catch (err) {
        err12.textContent = err.message || "Error al confirmar la entrega.";
        err12.hidden = false;
        btnEntrega.disabled = false;
      }
    });
  }
}
