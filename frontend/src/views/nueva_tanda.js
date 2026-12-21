import { ddMmAaaaAIso, esc, hoyDdMmAaaa, hoyIso, isoADdMmAaaa, mesAnioActual } from "../utils.js";

export function renderNuevaTanda(container, clientesSugeridos, handlers) {
  const fechaHoy = hoyDdMmAaaa();
  const fechaIso = hoyIso();
  const mesActual = mesAnioActual();

  const datalistOpciones = clientesSugeridos
    .map(
      (c) =>
        `<option value="${esc(c.cliente_nombre)}">${esc(
          c.cliente_ubicacion ? `${c.cliente_nombre} (${c.cliente_ubicacion})` : c.cliente_nombre
        )}</option>`
    )
    .join("");

  container.innerHTML = `
    <div class="view-header">
      <div>
        <h1>Nueva Tanda / Orden de Servicio</h1>
        <p class="view-subtitle">Captura rápida desde la orden física. El rango de series y la fecha de entrega se habilitan al final del flujo (pasos 11 y 12).</p>
      </div>
      <div class="header-actions">
        <a href="#tablero" class="btn btn-secondary">Volver al tablero</a>
      </div>
    </div>

    <form id="form-nueva-tanda" class="panel form-grid" novalidate>
      <h2>Datos de la Orden</h2>
      <div class="field-row">
        <div class="field">
          <label for="nt-folio">Folio de orden *</label>
          <input id="nt-folio" name="folio" type="text" required placeholder="Ej. 0145" autocomplete="off">
        </div>

        <div class="field">
          <label for="nt-tipo">Tipo de servicio *</label>
          <select id="nt-tipo" name="tipo_servicio" required>
            <option value="mantenimiento" selected>Mantenimiento</option>
            <option value="recarga">Recarga</option>
            <option value="baja">Baja</option>
          </select>
        </div>
      </div>

      <div class="field-row">
        <div class="field">
          <label for="nt-cliente">Cliente / Condominio *</label>
          <input id="nt-cliente" name="cliente_nombre" type="text" list="clientes-datalist" required placeholder="Nombre del cliente o condominio">
          <datalist id="clientes-datalist">${datalistOpciones}</datalist>
        </div>

        <div class="field">
          <label for="nt-ubicacion">Ubicación / Sucursal</label>
          <input id="nt-ubicacion" name="cliente_ubicacion" type="text" placeholder="Ej. Torre B, Sucursal Norte">
        </div>
      </div>

      <div class="field-row">
        <div class="field">
          <label for="nt-fecha">Fecha de recolección (DD/MM/AAAA) *</label>
          <div class="date-input-group">
            <input id="nt-fecha" name="fecha_recoleccion" type="text" required maxlength="10" value="${esc(fechaHoy)}" placeholder="DD/MM/AAAA">
            <button type="button" id="nt-fecha-btn" class="btn btn-secondary">Calendario</button>
            <input id="nt-fecha-picker" type="date" class="date-picker-hidden" tabindex="-1" value="${esc(fechaIso)}" aria-hidden="true">
          </div>
        </div>

        <div class="field">
          <label for="nt-mes-anio">Mes y año de collarín / etiqueta (MM/AAAA)</label>
          <input id="nt-mes-anio" name="mes_anio_servicio" type="text" maxlength="7" value="${esc(mesActual)}" placeholder="MM/AAAA">
        </div>
      </div>

      <h2>Desglose de Extintores</h2>
      <div class="field-row field-row-4">
        <div class="field">
          <label for="nt-pqs">PQS (kg) - Con collarín</label>
          <input id="nt-pqs" name="cantidad_pqs" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
        <div class="field">
          <label for="nt-co2">CO2 (lb) - Sin collarín</label>
          <input id="nt-co2" name="cantidad_co2" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
        <div class="field">
          <label for="nt-h2o">H2O (litros) - Sin collarín</label>
          <input id="nt-h2o" name="cantidad_h2o" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
        <div class="field">
          <label for="nt-limpios">Agentes limpios (HFC-236)</label>
          <input id="nt-limpios" name="cantidad_agentes_limpios" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
      </div>

      <div id="nt-calc-banner" class="calc-banner tabular" aria-live="polite">
        <span>Total extintores: <strong id="calc-total">0</strong></span>
        <span>Collarines / series requeridos (solo PQS): <strong id="calc-collarines">0</strong></span>
      </div>

      <div class="field">
        <label for="nt-obs">Observaciones de capacidades (opcional)</label>
        <textarea id="nt-obs" name="observaciones_capacidades" rows="2" placeholder="Ej. 30 de 6kg, 2 de 4.5kg"></textarea>
      </div>

      <h2>Datos Logísticos Extra (Opcionales)</h2>
      <div class="field-row">
        <div class="field">
          <label for="nt-rentados">Extintores rentados (prestados al cliente)</label>
          <input id="nt-rentados" name="extintores_rentados" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
        <div class="field">
          <label for="nt-hidro">Pruebas hidrostáticas requeridas</label>
          <input id="nt-hidro" name="pruebas_hidrostaticas" type="number" min="0" step="1" value="0" inputmode="numeric">
        </div>
      </div>

      <p id="nt-error" class="form-error" role="alert" hidden></p>

      <div class="header-actions" style="justify-content:flex-end;">
        <a href="#tablero" class="btn btn-secondary">Cancelar</a>
        <button type="submit" id="btn-crear-tanda" class="btn btn-primary">Registrar tanda en tablero</button>
      </div>
    </form>
  `;

  const form = container.querySelector("#form-nueva-tanda");
  const fechaTxt = container.querySelector("#nt-fecha");
  const fechaPicker = container.querySelector("#nt-fecha-picker");
  const fechaBtn = container.querySelector("#nt-fecha-btn");
  const tipoSelect = container.querySelector("#nt-tipo");
  const pqsInput = container.querySelector("#nt-pqs");
  const co2Input = container.querySelector("#nt-co2");
  const h2oInput = container.querySelector("#nt-h2o");
  const limpiosInput = container.querySelector("#nt-limpios");
  const calcTotal = container.querySelector("#calc-total");
  const calcCollarines = container.querySelector("#calc-collarines");
  const errBox = container.querySelector("#nt-error");
  const clienteInput = container.querySelector("#nt-cliente");
  const ubicacionInput = container.querySelector("#nt-ubicacion");

  // Autocompletar ubicación si el cliente coincide con uno existente
  clienteInput.addEventListener("change", () => {
    const val = clienteInput.value.trim().toLowerCase();
    const match = clientesSugeridos.find((c) => c.cliente_nombre.toLowerCase() === val);
    if (match && match.cliente_ubicacion && !ubicacionInput.value.trim()) {
      ubicacionInput.value = match.cliente_ubicacion;
    }
  });

  fechaBtn.addEventListener("click", () => {
    if (typeof fechaPicker.showPicker === "function") {
      fechaPicker.showPicker();
    } else {
      fechaPicker.focus();
      fechaPicker.click();
    }
  });

  fechaPicker.addEventListener("change", () => {
    const converted = isoADdMmAaaa(fechaPicker.value);
    if (converted) fechaTxt.value = converted;
  });

  fechaTxt.addEventListener("blur", () => {
    const iso = ddMmAaaaAIso(fechaTxt.value);
    if (iso) fechaPicker.value = iso;
  });

  function actualizarCalculos() {
    const pqs = Math.max(0, Number.parseInt(pqsInput.value || "0", 10) || 0);
    const co2 = Math.max(0, Number.parseInt(co2Input.value || "0", 10) || 0);
    const h2o = Math.max(0, Number.parseInt(h2oInput.value || "0", 10) || 0);
    const limpios = Math.max(0, Number.parseInt(limpiosInput.value || "0", 10) || 0);
    const total = pqs + co2 + h2o + limpios;
    const collarines = tipoSelect.value === "baja" ? 0 : pqs;
    calcTotal.textContent = String(total);
    calcCollarines.textContent = String(collarines);
  }

  [tipoSelect, pqsInput, co2Input, h2oInput, limpiosInput].forEach((el) => {
    el.addEventListener("input", actualizarCalculos);
    el.addEventListener("change", actualizarCalculos);
  });

  form.addEventListener("submit", async (e) => {
    e.preventDefault();
    errBox.hidden = true;
    errBox.textContent = "";

    const submitBtn = container.querySelector("#btn-crear-tanda");
    submitBtn.disabled = true;

    const payload = {
      folio: form.folio.value.trim(),
      cliente_nombre: form.cliente_nombre.value.trim(),
      cliente_ubicacion: form.cliente_ubicacion.value.trim(),
      tipo_servicio: form.tipo_servicio.value,
      fecha_recoleccion: form.fecha_recoleccion.value.trim(),
      mes_anio_servicio: form.mes_anio_servicio.value.trim() || null,
      cantidad_pqs: Number.parseInt(form.cantidad_pqs.value || "0", 10) || 0,
      cantidad_co2: Number.parseInt(form.cantidad_co2.value || "0", 10) || 0,
      cantidad_h2o: Number.parseInt(form.cantidad_h2o.value || "0", 10) || 0,
      cantidad_agentes_limpios:
        Number.parseInt(form.cantidad_agentes_limpios.value || "0", 10) || 0,
      observaciones_capacidades: form.observaciones_capacidades.value.trim(),
      extintores_rentados: Number.parseInt(form.extintores_rentados.value || "0", 10) || 0,
      pruebas_hidrostaticas: Number.parseInt(form.pruebas_hidrostaticas.value || "0", 10) || 0,
    };

    try {
      await handlers.onCrear(payload);
    } catch (err) {
      errBox.textContent = err.message || "Error al crear la tanda.";
      errBox.hidden = false;
      submitBtn.disabled = false;
    }
  });
}
