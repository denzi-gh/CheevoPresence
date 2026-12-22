{
  const { core, event } = window.__TAURI__;
  const log = document.getElementById("log");
  ["Normal", "Selten", "Sehr selten", "Serie", "Set komplett"].forEach((name, kind) => {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = `${kind + 1} ${name}`;
    button.addEventListener("click", () => core.invoke("fire", { kind }));
    document.getElementById("kinds").append(button);
  });
  document.getElementById("auto").addEventListener("change", ({ target }) => core.invoke("auto", { on: target.checked }));
  event.listen("state", ({ payload }) => { document.getElementById("state").textContent = payload; });
  event.listen("note", ({ payload }) => {
    log.textContent += `${payload}\n`;
    log.scrollTop = log.scrollHeight;
  });
}
