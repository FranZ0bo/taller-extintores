export function crearClienteWs({ onStatus, onEvent }) {
  let socket = null;
  let retryMs = 1000;
  let timer = null;
  let cerradoManual = false;
  let haConectadoAntes = false;

  function wsUrl() {
    const proto = window.location.protocol === "https:" ? "wss:" : "ws:";
    return `${proto}//${window.location.host}/ws`;
  }

  function conectar() {
    if (cerradoManual) return;
    if (socket && (socket.readyState === WebSocket.OPEN || socket.readyState === WebSocket.CONNECTING)) {
      return;
    }

    onStatus("connecting");
    socket = new WebSocket(wsUrl());

    socket.addEventListener("open", () => {
      retryMs = 1000;
      onStatus("live");
      if (haConectadoAntes) {
        onEvent({ type: "resync_requerido", payload: { motivo: "Reconexión tras corte de red" } });
      }
      haConectadoAntes = true;
    });

    socket.addEventListener("message", (ev) => {
      try {
        const msg = JSON.parse(ev.data);
        onEvent(msg);
      } catch {
        // Ignorar tramas no JSON
      }
    });

    socket.addEventListener("close", () => {
      if (cerradoManual) return;
      onStatus("offline");
      programarReconexion();
    });

    socket.addEventListener("error", () => {
      if (socket && socket.readyState === WebSocket.OPEN) {
        socket.close();
      }
    });
  }

  function programarReconexion() {
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => {
      timer = null;
      conectar();
    }, retryMs);
    retryMs = Math.min(retryMs * 1.6, 12000);
  }

  window.addEventListener("online", () => {
    retryMs = 1000;
    conectar();
  });

  conectar();

  return {
    cerrar() {
      cerradoManual = true;
      if (timer) clearTimeout(timer);
      if (socket) socket.close();
    },
  };
}
